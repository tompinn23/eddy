# MOONCAKE // DESIGN SYSTEM
**Version:** 1.1 (Strict Brutalism)
**Philosophy:** Cyber-Minimalism & Zero-Radius Geometry

---

## 1. Core Philosophy
The interface acts as a **tactical data terminal**. It prioritizes readability and precision over decoration.
* **Brutalist Structure:** Sharp lines, high-contrast borders, and "hard" shadows.
* **Zero Radius:** All elements (cards, buttons, inputs) have `0px` border-radius.
* **Data-First:** If it is a number, code, or value, it uses a Monospace font.

---

## 2. Typography
We use a strictly bifurcated font stack. **Never mix these roles.**

### A. Interface (UI Chrome)
* **Font:** `Inter Variable`
* **Usage:** Navigation, Headers, Labels, Button Text.
* **Weights:**
    * **800 (ExtraBold):** Headers (`h1`, `h2`), Logo, Navigation Items.
    * **600 (SemiBold):** Small Labels (e.g., "DOCKING ACCESS"), Button Text.
    * **400 (Regular):** Body copy.
* **Styling:** Headers and Labels are almost always `text-transform: uppercase`.

### B. Data (Content)
* **Font:** `IBM Plex Mono`
* **Usage:** User inputs, financial values, coordinates, percentages, timestamps, and IDs.
* **Weights:**
    * **400 (Regular):** Standard data.
    * **500 (Medium):** Input fields and highlighted values.

---

## 3. Color Palette
Functional definitions supporting automatic Light/Dark switching.

| Variable | Light Mode | Dark Mode | Usage |
| :--- | :--- | :--- | :--- |
| `--bg` | `#fefef8` | `#000000` | Main Page Background |
| `--surface` | `#f9f7e9` | `#1f1f1f` | Inputs, Table Rows, Secondary Cards |
| `--outline` | `#454545` | `#737373` | Borders (1px Solid) |
| `--color` | `#000000` | `#fefef8` | Primary Text |

### Semantic Accents
* **Gold** (`--accent-gold`): Finance, Trade, Market Balance.
* **Blue** (`--accent-blue`): Science, Fuel, Capacity, Navigation.
* **Red** (`--accent-red`): Danger, Low Fuel, Combat, Errors.
* **Green** (`--accent-green`): Success, Docking Access, Safe States.

---

## 4. Components & Geometry

### The Card (Strict)
The fundamental building block. No rounded corners. Hard shadows only.
```css
.card {
  border: 1px solid var(--outline);
  border-radius: 0px; /* STRICT */
  box-shadow: 5px 5px 0 var(--shadow-hard);
  padding: 1.5rem;
}
````

### Inputs & Buttons

Rectangular. No smoothing. Buttons invert color on hover.

```css
input, button {
  border-radius: 0px; /* STRICT */
  border: 1px solid var(--outline);
  font-family: var(--font-mono); /* Inputs use Mono */
}

button:hover {
  background: var(--color);
  color: var(--bg);
}
```

### Status Pills

Used for services (Refuel, Repair) and flags.

```css
.pill {
  border-radius: 0px; /* STRICT */
  border: 1px solid var(--outline);
  text-transform: uppercase;
  font-size: 0.7rem;
  padding: 2px 8px;
}
```

-----

## 5. Layout Grid

### Desktop

  * **Container:** Max-width `1400px` (Centered).
  * **Dashboard Grid:** `2fr 1fr` (Main Content | Sidebar).
  * **Gap:** `2rem`.

### Data Grids

Use auto-fit for flexible dashboard tiles that wrap automatically.

```css
.data-grid {
  display: grid;
  grid-template-columns: repeat(auto-fit, minmax(150px, 1fr));
  gap: 1.5rem;
}
```