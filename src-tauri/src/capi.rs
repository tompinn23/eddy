use crate::capi::data::{MarketResponse, ProfileResponse, ShipyardResponse};
use chrono::{DateTime, Duration, Utc};
use http_body_util::Full;
use hyper::body::{Bytes, Incoming};
use hyper::server::conn::http1;
use hyper::service::Service;
use hyper::{body, Request, Response, StatusCode};
use hyper_util::rt::TokioIo;
use oauth2::basic::{BasicClient, BasicErrorResponse, BasicRevocationErrorResponse, BasicTokenIntrospectionResponse, BasicTokenResponse};
use oauth2::{AccessToken, AuthUrl, AuthorizationCode, ClientId, CsrfToken, EndpointNotSet, EndpointSet, HttpClientError, PkceCodeChallenge, RedirectUrl, RefreshToken, RequestTokenError, Scope, StandardRevocableToken, TokenResponse, TokenUrl};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::borrow::Cow;
use std::io;
use std::net::SocketAddr;
use std::ops::Add;
use std::pin::Pin;
use std::string::ToString;
use std::sync::{Arc, LazyLock, RwLock};
use oauth2::http::Error;
use thiserror::Error;
use tokio::sync::{mpsc, Notify};
use tokio::task::JoinHandle;
use tokio::time::timeout;
use reqwest;
use reqwest::redirect;

mod data;

type OauthClient = oauth2::Client<BasicErrorResponse, BasicTokenResponse, BasicTokenIntrospectionResponse, StandardRevocableToken, BasicRevocationErrorResponse, EndpointSet, EndpointNotSet, EndpointNotSet, EndpointNotSet, EndpointSet>;

static CLIENT_ID: LazyLock<String> = LazyLock::new(|| {
    std::env::var("CLIENT_ID").unwrap_or_else(|_| {"5758c1f5-e107-4b47-ac1f-a4c2b855acdd".to_string()})
});

static AUTH_BASE_URL: &str = "https://auth.frontierstore.net";
static CAPI_URL: &str = "https://companion.orerve.net";

static REDIRECT_HTML: LazyLock<String> = LazyLock::new(|| {
    include_str!("redirect.html").to_string()
});

#[derive(Error, Debug)]
pub enum CAPIError {
    #[error(transparent)]
    ReqwestError(#[from] reqwest::Error),
    #[error(transparent)]
    Oauth2UrlError(#[from] oauth2::url::ParseError),
    #[error(transparent)]
    IOError(#[from] io::Error),
    #[error(transparent)]
    RequestTokenError(#[from] RequestTokenError<HttpClientError<reqwest::Error>, BasicErrorResponse>),
    #[error("Oauth2 Failure")]
    Oauth2Error,
    #[error("Oauth2 Timeout")]
    Oauth2Timeout,
    #[error("Missing Refresh Token")]
    MissingRefreshToken,
    #[error("Missing Access Token")]
    MissingAccessToken,
    #[error("Token Expired")]
    TokenExpired,
    #[error("Invalid Access Token")]
    InvalidAccessToken,
    #[error("CAPI Down for Maintenance")]
    DownForMaintenance,
    #[error("API error {0}")]
    APIError(StatusCode),
}

#[derive(Debug, Clone)]
pub struct Client {
    tokens: Arc<RwLock<Tokens>>,
    refresh_lock: Arc<tokio::sync::Mutex<()>>,
    inner: reqwest::Client,
    oauth_client: Arc<OauthClient>
}

#[derive(Debug, Default)]
struct Tokens {
    token: Option<AccessToken>,
    refresh_token: Option<RefreshToken>,
    expires: DateTime<Utc>,
}

impl Client {
    pub fn new() -> Result<Self, CAPIError> {
        let client = BasicClient::new(ClientId::new(CLIENT_ID.to_string()))
            .set_auth_uri(AuthUrl::new(format!("{}/auth", AUTH_BASE_URL))?)
            .set_token_uri(TokenUrl::new(format!("{}/token", AUTH_BASE_URL))?);

        let http_client = reqwest::ClientBuilder::new()
            .redirect(redirect::Policy::none())
            .build()?;

        Ok(Self {
            tokens: Arc::new(RwLock::new(Default::default())),
            refresh_lock: Arc::new(tokio::sync::Mutex::new(())),
            inner: http_client,
            oauth_client: Arc::new(client),
        })
    }

    pub fn load(refresh_token: &str) -> Result<Self, CAPIError> {
        let token = RefreshToken::new(refresh_token.to_string());
        let ret = Self::new()?;
        ret.tokens.write().expect("Token Lock Failure").refresh_token = Some(token);
        Ok(ret)
    }

    async fn start(&self) -> Result<(u16, mpsc::Receiver<RedirectResult>, JoinHandle<Result<(), io::Error>>, Arc<Notify>), CAPIError> {
        let (tx, rx) = mpsc::channel::<RedirectResult>(1);
        let listener = tokio::net::TcpListener::bind(SocketAddr::from(([127, 0, 0, 1], 0))).await?;
        let port = listener.local_addr()?.port();

        let shutdown = Arc::new(Notify::new());
        let shutdown_clone = shutdown.clone();

        log::info!("spawning server on {} for Oauth2 redirect", port);
        let server_handle = tokio::spawn(async move {
            let svc = RedirectService { tx };

            loop {
                tokio::select! {
            result = listener.accept() => {
                let (stream, _) = result?;
                let io = TokioIo::new(stream);
                let svc_clone = svc.clone();
                let shutdown = shutdown.clone();

                tokio::spawn(async move {
                    let conn = http1::Builder::new()
                        .serve_connection(io, svc_clone);

                    tokio::select! {
                        result = conn => {
                            if let Err(e) = result {
                                log::warn!("Error: {}", e);
                            }
                        }
                        _ = shutdown.notified() => {
                            // Connection will be dropped
                        }
                    }
                });
            }
            _ = shutdown.notified() => {
                log::info!("Shutting down...");
                break;
            }
        }
            }
            Ok::<_, io::Error>(())
        });


        Ok((port, rx, server_handle, shutdown_clone))
    }

    async fn refresh_token(&self) -> Result<(), CAPIError> {
        {
            let tokens = self.tokens.read().expect("Token Lock Failure");
            if tokens.expires > Utc::now() {
                return Ok(());
            }
        }

        let _guard = self.refresh_lock.lock().await;

        let refresh = {
            let tokens = self.tokens.read().expect("Token Lock Failure");
            if tokens.expires > Utc::now() {
                return Ok(());
            }

            match &tokens.refresh_token {
                Some(r) => r.clone(),
                None => return Err(CAPIError::MissingRefreshToken),
            }
        };


        let token = self.oauth_client
            .exchange_refresh_token(&refresh)
            .request_async(&self.inner)
            .await?;

        let mut tokens = self.tokens.write().expect("Token Lock Failure");
        tokens.token = Some(token.access_token().clone());
        tokens.refresh_token = token.refresh_token().cloned();
        tokens.expires = Utc::now()
            .add(token.expires_in().unwrap())
            .add(Duration::minutes(-5));

        Ok(())
    }

    pub async fn start_auth(&mut self, open_url: impl FnOnce(&str) -> Result<(), io::Error> + Send) -> Result<RefreshToken, CAPIError> {
        let (port, mut recevier, handle, shutdown) = self.start().await?;

        let (pkce_challenge, pkce_verifier) = PkceCodeChallenge::new_random_sha256();

        let redirect = RedirectUrl::new(format!("http://localhost:{}/redirect", port))?;

        let (auth_url, state1) = self.oauth_client
            .authorize_url(CsrfToken::new_random)
            .add_scope(Scope::new("capi".to_string()))
            .add_scope(Scope::new("auth".to_string()))
            .add_extra_param("audience", "frontier,steam,epic")
            .set_pkce_challenge(pkce_challenge)
            .set_redirect_uri(Cow::Borrowed(&redirect))
            .url();

        open_url(auth_url.as_str())?;

        let refresh = if let Ok(Some(res)) = timeout(std::time::Duration::from_secs(30), recevier.recv()).await {
            log::info!("oauth result: {:?}", res);
            shutdown.notify_waiters();
            match handle.await {
                Ok(Err(e)) => log::warn!("server error: {:?}", e),
                _ => {}
            }

            let state1 = Sha256::digest(state1.secret());
            let state2 = Sha256::digest(res.state);
            if state2 != state1 {
                return Err(CAPIError::Oauth2Error);
            }

            let token_result = match self.oauth_client.exchange_code(AuthorizationCode::new(res.code))
                .set_pkce_verifier(pkce_verifier)
                .set_redirect_uri(Cow::Borrowed(&redirect))
                .request_async(&self.inner).await {
                Ok(token) => token,
                Err(e) => {
                    log::error!("oauth error: {}", e);
                    return Err(e.into())
                },
            };

            let refresh = token_result.refresh_token().cloned().ok_or(CAPIError::MissingRefreshToken)?;

            let mut tokens = self.tokens.write().expect("Token Lock Failure");

            tokens.token = Some(token_result.access_token().clone());
            tokens.refresh_token = token_result.refresh_token().cloned();
            tokens.expires = Utc::now().add(token_result.expires_in().unwrap());
            refresh
        } else {
            return Err(CAPIError::Oauth2Timeout);
        };

        Ok(refresh)
    }

    pub async fn profile(&self) -> Result<data::ProfileResponse, CAPIError> {
        self.refresh_token().await?;

        let tokens = self.tokens.read().expect("Token Lock Failure");
        let token = tokens.token.as_ref()
            .ok_or(CAPIError::MissingAccessToken)?;

        let res = self.inner
            .get(format!("{}/profile", CAPI_URL))
            .bearer_auth(token.secret())
            .send()
            .await?;

        match res.status() {
            StatusCode::OK => Ok(res.json::<ProfileResponse>().await?),
            StatusCode::UNAUTHORIZED => Err(CAPIError::InvalidAccessToken),
            StatusCode::IM_A_TEAPOT => Err(CAPIError::DownForMaintenance),
            v => Err(CAPIError::APIError(v)),
        }
    }

    pub async fn shipyard(&self) -> Result<data::ShipyardResponse, CAPIError> {
        self.refresh_token().await?;

        let tokens = self.tokens.read().expect("Token Lock Failure");
        let token = tokens.token.as_ref()
            .ok_or(CAPIError::MissingAccessToken)?;

        let res = self.inner
            .get(format!("{}/shipyard", CAPI_URL))
            .bearer_auth(token.secret())
            .send()
            .await?;

        match res.status() {
            StatusCode::OK => Ok(res.json::<ShipyardResponse>().await?),
            StatusCode::UNAUTHORIZED => Err(CAPIError::InvalidAccessToken),
            StatusCode::IM_A_TEAPOT => Err(CAPIError::DownForMaintenance),
            v => Err(CAPIError::APIError(v)),
        }
    }

    pub async fn market(&self) -> Result<data::MarketResponse, CAPIError> {
        self.refresh_token().await?;

        let tokens = self.tokens.read().expect("Token Lock Failure");
        let token = tokens.token.as_ref()
            .ok_or(CAPIError::MissingAccessToken)?;

        let res = self.inner
            .get(format!("{}/market", CAPI_URL))
            .bearer_auth(token.secret())
            .send()
            .await?;

        match res.status() {
            StatusCode::OK => Ok(res.json::<MarketResponse>().await?),
            StatusCode::UNAUTHORIZED => Err(CAPIError::InvalidAccessToken),
            StatusCode::IM_A_TEAPOT => Err(CAPIError::DownForMaintenance),
            v => Err(CAPIError::APIError(v)),
        }
    }
}

#[derive(Serialize, Deserialize, Debug)]
struct RedirectResult {
    code: String,
    state: String
}

#[derive(Debug, Clone)]
struct RedirectService {
    tx: mpsc::Sender<RedirectResult>,
}

impl Service<Request<body::Incoming>> for RedirectService {
    type Response = Response<Full<Bytes>>;
    type Error = hyper::Error;
    type Future = Pin<Box<dyn Future<Output = Result<Self::Response, Self::Error>> + Send>>;

    fn call(&self, req: Request<Incoming>) -> Self::Future {
        let tx = self.tx.clone();

        Box::pin(async move {
            fn make_response(status: StatusCode, body: String) -> Result<Response<Full<Bytes>>, hyper::Error> {
                let mut res = Response::new(Full::new(Bytes::from(body)));
                *res.status_mut() = status;
                Ok(res)
            }

            let uri = req.uri();
            let res = match uri.path() {
                "/redirect" => {
                    if let Some(query) = uri.query()
                        && let Ok(params) = serde_urlencoded::from_str::<RedirectResult>(query)
                    {
                        let _ = tx.send(params).await;
                        make_response(StatusCode::OK, REDIRECT_HTML.to_string())
                    } else {
                        make_response(StatusCode::BAD_REQUEST, "Missing Request Parameters".to_owned())
                    }
                },
                _ => make_response(StatusCode::NOT_FOUND, "Nothing here".to_string())
            };

            res
        })
    }
}