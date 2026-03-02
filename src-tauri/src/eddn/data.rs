use serde::{Deserialize, Serialize};
use macros::AutoFrom;
use crate::journal;

#[derive(Serialize, Deserialize, Debug)]
pub struct EDDNMessage {
    #[serde(rename = "$schemaRef")]
    pub schema_ref: String,
    pub header: EDDNHeader,
    pub message: Message,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct EDDNHeader {
    #[serde(rename = "uploaderID")]
    pub uploader: String,
    #[serde(rename = "gameversion")]
    pub game_version: String,
    #[serde(rename = "gamebuild")]
    pub game_build: String,
    #[serde(rename = "softwareName")]
    pub software_name: String,
    #[serde(rename = "softwareVersion")]
    pub software_version: String,
}

#[derive(Deserialize, Serialize, Debug)]
#[serde(tag = "event")]
pub enum Message {
    CodexEntry(CodexEntry)
}

#[derive(Deserialize, Serialize, Debug, AutoFrom)]
#[serde(deny_unknown_fields)]
#[from_type(crate::schema2::CodexEntry)]
pub struct CodexEntry {
    #[required]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub horizons: Option<bool>,
    #[required]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub odyssey: Option<bool>,
    #[required]
    #[serde(rename = "StarPos")]
    pub star_pos: Vec<f64>,
    #[serde(
        rename = "BodyID",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub body_id: Option<i64>,
    #[serde(rename = "Category")]
    pub category: String,
    #[serde(rename = "EntryID")]
    pub entry_id: i64,
    #[serde(
        rename = "Latitude",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub latitude: Option<f64>,
    #[serde(
        rename = "Longitude",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub longitude: Option<f64>,
    #[serde(rename = "Name")]
    pub name: String,
    #[doc = "The NearestDestination is added if within 50km of a location listed in the navigation panel"]
    #[serde(
        rename = "NearestDestination",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub nearest_destination: Option<String>,
    #[serde(rename = "Region")]
    pub region: String,
    #[serde(rename = "SubCategory")]
    pub sub_category: String,
    #[serde(rename = "System")]
    pub system: String,
    #[serde(rename = "SystemAddress")]
    pub system_address: i64,
    #[doc = "Timestamp in UTC, ISO 8601"]
    pub timestamp: ::chrono::DateTime<::chrono::offset::Utc>,
    #[doc = "The Traits field is only available for entries that have unlocked traits"]
    #[serde(
        rename = "Traits",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub traits: Vec<String>,
    #[serde(
        rename = "VoucherAmount",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub voucher_amount: Option<i64>,
}
