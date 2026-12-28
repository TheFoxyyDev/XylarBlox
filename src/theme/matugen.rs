#[cfg(target_os = "linux")]
use gtk::glib;
#[cfg(target_os = "linux")]
use serde_json::Value;
#[cfg(target_os = "linux")]
use std::collections::HashMap;
#[cfg(target_os = "linux")]
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rgb {
    pub red: u8,
    pub green: u8,
    pub blue: u8,
}

impl Rgb {
    pub const fn new(red: u8, green: u8, blue: u8) -> Self {
        Self { red, green, blue }
    }

    #[cfg(target_os = "linux")]
    pub fn parse(raw: &str) -> Option<Self> {
        let value = raw.trim().trim_end_matches(';').trim();
        if let Some(hex) = value.strip_prefix('#') {
            return Self::parse_hex(hex);
        }
        Self::parse_rgb_function(value)
    }

    #[cfg(target_os = "linux")]
    fn parse_hex(hex: &str) -> Option<Self> {
        match hex.len() {
            3 => Some(Self::new(
                u8::from_str_radix(&hex[0..1], 16).ok()? * 17,
                u8::from_str_radix(&hex[1..2], 16).ok()? * 17,
                u8::from_str_radix(&hex[2..3], 16).ok()? * 17,
            )),
            6 | 8 => Some(Self::new(
                u8::from_str_radix(&hex[0..2], 16).ok()?,
                u8::from_str_radix(&hex[2..4], 16).ok()?,
                u8::from_str_radix(&hex[4..6], 16).ok()?,
            )),
            _ => None,
        }
    }

    #[cfg(target_os = "linux")]
    fn parse_rgb_function(value: &str) -> Option<Self> {
        let inner = value
            .strip_prefix("rgba(")
            .or_else(|| value.strip_prefix("rgb("))?
            .strip_suffix(')')?;
        let mut parts = inner
            .split([',', '/'])
            .flat_map(|part| part.split_whitespace());
        Some(Self::new(
            parse_channel(parts.next()?)?,
            parse_channel(parts.next()?)?,
            parse_channel(parts.next()?)?,
        ))
    }

    pub fn hex(self) -> String {
        format!("#{:02x}{:02x}{:02x}", self.red, self.green, self.blue)
    }

    pub fn is_light(self) -> bool {
        let channel = |value: u8| {
            let normalized = f64::from(value) / 255.0;
            if normalized <= 0.04045 {
                normalized / 12.92
            } else {
                ((normalized + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * channel(self.red) + 0.7152 * channel(self.green) + 0.0722 * channel(self.blue)
            > 0.36
    }

    pub fn mix(self, other: Self, weight: f64) -> Self {
        let weight = weight.clamp(0.0, 1.0);
        let blend = |from: u8, to: u8| {
            (f64::from(from) * (1.0 - weight) + f64::from(to) * weight)
                .round()
                .clamp(0.0, 255.0) as u8
        };
        Self::new(
            blend(self.red, other.red),
            blend(self.green, other.green),
            blend(self.blue, other.blue),
        )
    }

    #[cfg(target_os = "linux")]
    pub fn contrast_text(self) -> Self {
        if self.is_light() {
            Self::new(0x14, 0x17, 0x1f)
        } else {
            Self::new(0xf4, 0xf6, 0xfb)
        }
    }
}

#[cfg(target_os = "linux")]
fn parse_channel(text: &str) -> Option<u8> {
    if let Some(percent) = text.strip_suffix('%') {
        let value = percent.parse::<f64>().ok()?;
        return Some((value.clamp(0.0, 100.0) * 2.55).round() as u8);
    }
    let value = text.parse::<f64>().ok()?;
    Some(value.round().clamp(0.0, 255.0) as u8)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MaterialPalette {
    pub surface: Rgb,
    pub surface_container_lowest: Rgb,
    pub surface_container_low: Rgb,
    pub surface_container: Rgb,
    pub surface_container_high: Rgb,
    pub surface_container_highest: Rgb,
    pub on_surface: Rgb,
    pub on_surface_variant: Rgb,
    pub primary: Rgb,
    pub on_primary: Rgb,
    pub primary_container: Rgb,
    pub on_primary_container: Rgb,
    pub secondary_container: Rgb,
    pub on_secondary_container: Rgb,
    pub tertiary: Rgb,
    pub tertiary_container: Rgb,
    pub outline: Rgb,
    pub outline_variant: Rgb,
    pub error: Rgb,
    pub error_container: Rgb,
    pub on_error_container: Rgb,
}

impl MaterialPalette {
    pub const fn end4_default() -> Self {
        Self {
            surface: Rgb::new(0x11, 0x13, 0x18),
            surface_container_lowest: Rgb::new(0x0c, 0x0e, 0x13),
            surface_container_low: Rgb::new(0x19, 0x1c, 0x22),
            surface_container: Rgb::new(0x1d, 0x20, 0x26),
            surface_container_high: Rgb::new(0x27, 0x2a, 0x31),
            surface_container_highest: Rgb::new(0x32, 0x35, 0x3c),
            on_surface: Rgb::new(0xe2, 0xe2, 0xe9),
            on_surface_variant: Rgb::new(0xc3, 0xc6, 0xd1),
            primary: Rgb::new(0xae, 0xc6, 0xff),
            on_primary: Rgb::new(0x12, 0x2f, 0x60),
            primary_container: Rgb::new(0x2b, 0x46, 0x78),
            on_primary_container: Rgb::new(0xd8, 0xe2, 0xff),
            secondary_container: Rgb::new(0x3f, 0x47, 0x59),
            on_secondary_container: Rgb::new(0xdb, 0xe2, 0xf9),
            tertiary: Rgb::new(0xde, 0xbc, 0xdf),
            tertiary_container: Rgb::new(0x58, 0x3e, 0x5b),
            outline: Rgb::new(0x8d, 0x90, 0x9b),
            outline_variant: Rgb::new(0x43, 0x47, 0x50),
            error: Rgb::new(0xff, 0xb4, 0xab),
            error_container: Rgb::new(0x93, 0x00, 0x0a),
            on_error_container: Rgb::new(0xff, 0xda, 0xd6),
        }
    }

    pub fn is_light(self) -> bool {
        self.surface.is_light()
    }

    pub fn css_variables(self) -> String {
        let light = self.is_light();
        let primary_hover = self.primary.mix(self.on_primary, 0.1);
        let primary_active = self.primary.mix(self.on_primary, 0.18);
        let secondary_hover = self
            .secondary_container
            .mix(self.on_secondary_container, 0.08);
        let secondary_active = self
            .secondary_container
            .mix(self.on_secondary_container, 0.16);
        let error_hover = self.error_container.mix(self.on_error_container, 0.1);
        let shadow = if light {
            Rgb::new(0x16, 0x1b, 0x26)
        } else {
            Rgb::new(0x00, 0x00, 0x00)
        };
        let warning = if light {
            Rgb::new(0x8a, 0x52, 0x00)
        } else {
            Rgb::new(0xf6, 0xc1, 0x77)
        };
        let success = if light {
            Rgb::new(0x1b, 0x6e, 0x36)
        } else {
            Rgb::new(0x9d, 0xd6, 0xa8)
        };

        format!(
            "@define-color m3_surface {surface};\n\
             @define-color m3_surface_container_lowest {lowest};\n\
             @define-color m3_surface_container_low {low};\n\
             @define-color m3_surface_container {container};\n\
             @define-color m3_surface_container_high {high};\n\
             @define-color m3_surface_container_highest {highest};\n\
             @define-color m3_on_surface {on_surface};\n\
             @define-color m3_on_surface_variant {on_surface_variant};\n\
             @define-color m3_primary {primary};\n\
             @define-color m3_on_primary {on_primary};\n\
             @define-color m3_primary_hover {primary_hover};\n\
             @define-color m3_primary_active {primary_active};\n\
             @define-color m3_primary_container {primary_container};\n\
             @define-color m3_on_primary_container {on_primary_container};\n\
             @define-color m3_secondary_container {secondary_container};\n\
             @define-color m3_on_secondary_container {on_secondary_container};\n\
             @define-color m3_secondary_container_hover {secondary_hover};\n\
             @define-color m3_secondary_container_active {secondary_active};\n\
             @define-color m3_tertiary {tertiary};\n\
             @define-color m3_tertiary_container {tertiary_container};\n\
             @define-color m3_outline {outline};\n\
             @define-color m3_outline_variant {outline_variant};\n\
             @define-color m3_error {error};\n\
             @define-color m3_error_container {error_container};\n\
             @define-color m3_on_error_container {on_error_container};\n\
             @define-color m3_error_container_hover {error_hover};\n\
             @define-color m3_shadow {shadow};\n\
             @define-color m3_warning {warning};\n\
             @define-color m3_success {success};\n\
             @define-color window_bg_color {surface};\n\
             @define-color window_fg_color {on_surface};\n\
             @define-color view_bg_color {low};\n\
             @define-color view_fg_color {on_surface};\n\
             @define-color headerbar_bg_color transparent;\n\
             @define-color headerbar_fg_color {on_surface};\n\
             @define-color sidebar_bg_color {low};\n\
             @define-color sidebar_fg_color {on_surface};\n\
             @define-color card_bg_color {container};\n\
             @define-color card_fg_color {on_surface};\n\
             @define-color popover_bg_color {high};\n\
             @define-color popover_fg_color {on_surface};\n\
             @define-color dialog_bg_color {high};\n\
             @define-color dialog_fg_color {on_surface};\n\
             @define-color accent_bg_color {primary};\n\
             @define-color accent_fg_color {on_primary};\n\
             @define-color accent_color {primary};\n\
             @define-color destructive_bg_color {error_container};\n\
             @define-color destructive_fg_color {on_error_container};\n\
             @define-color destructive_color {error};\n\
             @define-color error_color {error};\n\
             @define-color warning_color {warning};\n\
             @define-color success_color {success};\n\
             :root {{\n\
               --window-bg-color: {surface};\n\
               --window-fg-color: {on_surface};\n\
               --view-bg-color: {low};\n\
               --view-fg-color: {on_surface};\n\
               --card-bg-color: {container};\n\
               --card-fg-color: {on_surface};\n\
               --popover-bg-color: {high};\n\
               --popover-fg-color: {on_surface};\n\
               --dialog-bg-color: {high};\n\
               --dialog-fg-color: {on_surface};\n\
               --accent-bg-color: {primary};\n\
               --accent-fg-color: {on_primary};\n\
               --accent-color: {primary};\n\
               --error-color: {error};\n\
               --warning-color: {warning};\n\
               --success-color: {success};\n\
             }}\n",
            surface = self.surface.hex(),
            lowest = self.surface_container_lowest.hex(),
            low = self.surface_container_low.hex(),
            container = self.surface_container.hex(),
            high = self.surface_container_high.hex(),
            highest = self.surface_container_highest.hex(),
            on_surface = self.on_surface.hex(),
            on_surface_variant = self.on_surface_variant.hex(),
            primary = self.primary.hex(),
            on_primary = self.on_primary.hex(),
            primary_hover = primary_hover.hex(),
            primary_active = primary_active.hex(),
            primary_container = self.primary_container.hex(),
            on_primary_container = self.on_primary_container.hex(),
            secondary_container = self.secondary_container.hex(),
            on_secondary_container = self.on_secondary_container.hex(),
            secondary_hover = secondary_hover.hex(),
            secondary_active = secondary_active.hex(),
            tertiary = self.tertiary.hex(),
            tertiary_container = self.tertiary_container.hex(),
            outline = self.outline.hex(),
            outline_variant = self.outline_variant.hex(),
            error = self.error.hex(),
            error_container = self.error_container.hex(),
            on_error_container = self.on_error_container.hex(),
            error_hover = error_hover.hex(),
            shadow = shadow.hex(),
            warning = warning.hex(),
            success = success.hex(),
        )
    }

    pub fn logo_tone_css(self) -> String {
        let glow = format!(
            "0 0 26px rgba({}, {}, {}, {})",
            self.primary.red,
            self.primary.green,
            self.primary.blue,
            if self.is_light() { 0.24 } else { 0.3 }
        );
        let filter = if self.is_light() {
            "invert(0.86) saturate(1.1)"
        } else {
            "brightness(0.96)"
        };
        format!(
            ".material .app-icon.player-icon {{ filter: {filter}; }}\n\
             .material .client-surface .app-icon.player-icon {{ filter: {filter} drop-shadow({glow}); }}\n"
        )
    }

    #[cfg(target_os = "linux")]
    fn from_tokens(tokens: &HashMap<String, Rgb>) -> Option<Self> {
        let pick = |names: &[&str]| names.iter().find_map(|name| tokens.get(*name).copied());
        let surface = pick(&["surface", "background", "window_bg_color", "view_bg_color"])?;
        let primary = pick(&["primary", "accent_bg_color", "accent_color"])?;
        let on_surface = pick(&[
            "on_surface",
            "on_background",
            "window_fg_color",
            "view_fg_color",
        ])
        .unwrap_or_else(|| surface.contrast_text());

        let light = surface.is_light();
        let lift = if light {
            Rgb::new(0x00, 0x00, 0x00)
        } else {
            Rgb::new(0xff, 0xff, 0xff)
        };
        let sink = if light {
            Rgb::new(0xff, 0xff, 0xff)
        } else {
            Rgb::new(0x00, 0x00, 0x00)
        };

        let surface_container_lowest = pick(&["surface_container_lowest"])
            .unwrap_or_else(|| surface.mix(sink, if light { 0.7 } else { 0.28 }));
        let surface_container_low = pick(&["surface_container_low", "sidebar_bg_color"])
            .unwrap_or_else(|| {
                surface
                    .mix(lift, if light { 0.03 } else { 0.05 })
                    .mix(primary, 0.03)
            });
        let surface_container = pick(&["surface_container", "card_bg_color", "view_bg_color"])
            .unwrap_or_else(|| {
                surface
                    .mix(lift, if light { 0.05 } else { 0.08 })
                    .mix(primary, 0.04)
            });
        let surface_container_high = pick(&[
            "surface_container_high",
            "popover_bg_color",
            "dialog_bg_color",
        ])
        .unwrap_or_else(|| {
            surface
                .mix(lift, if light { 0.08 } else { 0.13 })
                .mix(primary, 0.05)
        });
        let surface_container_highest = pick(&["surface_container_highest"]).unwrap_or_else(|| {
            surface
                .mix(lift, if light { 0.11 } else { 0.18 })
                .mix(primary, 0.06)
        });
        let on_surface_variant =
            pick(&["on_surface_variant"]).unwrap_or_else(|| on_surface.mix(surface, 0.24));

        let on_primary =
            pick(&["on_primary", "accent_fg_color"]).unwrap_or_else(|| primary.contrast_text());
        let primary_container = pick(&["primary_container"]).unwrap_or_else(|| {
            if light {
                primary.mix(Rgb::new(0xff, 0xff, 0xff), 0.72)
            } else {
                primary.mix(surface, 0.65)
            }
        });
        let on_primary_container =
            pick(&["on_primary_container"]).unwrap_or_else(|| primary_container.contrast_text());

        let secondary_container = pick(&["secondary_container"]).unwrap_or_else(|| {
            if light {
                primary.mix(surface_container_high, 0.72)
            } else {
                surface_container_high.mix(primary, 0.18)
            }
        });
        let on_secondary_container = pick(&["on_secondary_container"])
            .unwrap_or_else(|| secondary_container.contrast_text());

        let tertiary = pick(&["tertiary"]).unwrap_or_else(|| primary.mix(on_surface, 0.28));
        let tertiary_container =
            pick(&["tertiary_container"]).unwrap_or_else(|| tertiary.mix(surface, 0.65));

        let outline = pick(&["outline"]).unwrap_or_else(|| on_surface.mix(surface, 0.45));
        let outline_variant = pick(&["outline_variant", "headerbar_border_color"])
            .unwrap_or_else(|| on_surface.mix(surface, 0.76));

        let default_error = if light {
            Rgb::new(0xba, 0x1a, 0x1a)
        } else {
            Rgb::new(0xff, 0xb4, 0xab)
        };
        let error = pick(&["error", "destructive_color", "error_color"]).unwrap_or(default_error);
        let error_container = pick(&["error_container", "destructive_bg_color", "error_bg_color"])
            .unwrap_or_else(|| {
                if light {
                    error.mix(Rgb::new(0xff, 0xff, 0xff), 0.78)
                } else {
                    error.mix(Rgb::new(0x28, 0x00, 0x03), 0.56)
                }
            });
        let on_error_container = pick(&[
            "on_error_container",
            "destructive_fg_color",
            "error_fg_color",
        ])
        .unwrap_or_else(|| error_container.contrast_text());

        Some(Self {
            surface,
            surface_container_lowest,
            surface_container_low,
            surface_container,
            surface_container_high,
            surface_container_highest,
            on_surface,
            on_surface_variant,
            primary,
            on_primary,
            primary_container,
            on_primary_container,
            secondary_container,
            on_secondary_container,
            tertiary,
            tertiary_container,
            outline,
            outline_variant,
            error,
            error_container,
            on_error_container,
        })
    }
}

#[cfg(target_os = "linux")]
pub fn load_or_default() -> MaterialPalette {
    linux_sources::load().unwrap_or_else(MaterialPalette::end4_default)
}

#[cfg(not(target_os = "linux"))]
pub fn load_or_default() -> MaterialPalette {
    MaterialPalette::end4_default()
}

#[cfg(target_os = "linux")]
mod linux_sources {
    use super::*;

    pub fn load() -> Option<MaterialPalette> {
        candidate_paths()
            .iter()
            .find_map(|path| load_from_file(path))
    }

    fn state_dir() -> PathBuf {
        std::env::var_os("XDG_STATE_HOME")
            .filter(|dir| !dir.is_empty())
            .map(PathBuf::from)
            .unwrap_or_else(|| glib::home_dir().join(".local/state"))
    }

    fn candidate_paths() -> [PathBuf; 8] {
        let config = glib::user_config_dir();
        let cache = glib::user_cache_dir();
        let state = state_dir();
        [
            config.join("xylarblox/colors.json"),
            state.join("quickshell/user/generated/colors.json"),
            cache.join("ags/user/generated/material_colors.scss"),
            state.join("ags/user/generated/material_colors.scss"),
            config.join("matugen/colors.json"),
            cache.join("matugen/colors.json"),
            config.join("gtk-4.0/colors.css"),
            config.join("gtk-4.0/gtk.css"),
        ]
    }

    fn load_from_file(path: &Path) -> Option<MaterialPalette> {
        let contents = std::fs::read_to_string(path).ok()?;
        let extension = path
            .extension()
            .and_then(|ext| ext.to_str())
            .map(str::to_ascii_lowercase);
        let tokens = match extension.as_deref() {
            Some("json") => parse_json_tokens(&contents),
            Some("scss") => parse_scss_tokens(&contents),
            Some("css") => parse_css_tokens(&contents, path.parent(), true),
            _ => None,
        }?;
        if path.file_name().and_then(|name| name.to_str()) == Some("gtk.css")
            && !looks_like_complete_gtk_palette(&tokens)
        {
            return None;
        }
        MaterialPalette::from_tokens(&tokens)
    }

    pub(super) fn looks_like_complete_gtk_palette(tokens: &HashMap<String, Rgb>) -> bool {
        let has_background = tokens.contains_key("surface")
            || tokens.contains_key("background")
            || tokens.contains_key("window_bg_color");
        let has_foreground =
            tokens.contains_key("on_surface") || tokens.contains_key("window_fg_color");
        let has_accent = tokens.contains_key("primary")
            || tokens.contains_key("accent_bg_color")
            || tokens.contains_key("accent_color");
        has_background && has_foreground && has_accent
    }

    pub(super) fn parse_json_tokens(contents: &str) -> Option<HashMap<String, Rgb>> {
        let parsed: Value = serde_json::from_str(contents).ok()?;
        let root = parsed.as_object()?;
        let preferred_mode = preferred_mode_from_json(root);
        let mut tokens = HashMap::new();

        if let Some(colors) = root.get("colors").and_then(Value::as_object) {
            if let Some(mode_map) = colors.get(preferred_mode).and_then(Value::as_object) {
                collect_json_color_map(mode_map, preferred_mode, &mut tokens);
            }
            collect_json_color_map(colors, preferred_mode, &mut tokens);
        }
        collect_json_color_map(root, preferred_mode, &mut tokens);

        (!tokens.is_empty()).then_some(tokens)
    }

    fn preferred_mode_from_json(root: &serde_json::Map<String, Value>) -> &'static str {
        if let Some(mode) = root.get("mode").and_then(Value::as_str) {
            if mode.eq_ignore_ascii_case("light") {
                return "light";
            }
            if mode.eq_ignore_ascii_case("dark") {
                return "dark";
            }
        }
        if let Some(is_dark) = root.get("is_dark_mode").and_then(Value::as_bool) {
            return if is_dark { "dark" } else { "light" };
        }
        "dark"
    }

    fn collect_json_color_map(
        map: &serde_json::Map<String, Value>,
        preferred_mode: &str,
        tokens: &mut HashMap<String, Rgb>,
    ) {
        for (raw_key, value) in map {
            if let Some(rgb) = extract_json_rgb(value, preferred_mode) {
                let key = normalize_token_key(raw_key);
                if !key.is_empty() {
                    tokens.entry(key).or_insert(rgb);
                }
            }
        }
    }

    fn extract_json_rgb(value: &Value, preferred_mode: &str) -> Option<Rgb> {
        match value {
            Value::String(text) => Rgb::parse(text),
            Value::Object(object) => {
                if let Some(hex) = object.get("hex").and_then(Value::as_str) {
                    return Rgb::parse(hex);
                }
                if let Some(color) = object.get("color").and_then(Value::as_str) {
                    return Rgb::parse(color);
                }
                for branch in ["default", preferred_mode, "dark", "light"] {
                    if let Some(nested) = object.get(branch)
                        && let Some(rgb) = extract_json_rgb(nested, preferred_mode)
                    {
                        return Some(rgb);
                    }
                }
                None
            }
            _ => None,
        }
    }

    pub(super) fn parse_scss_tokens(contents: &str) -> Option<HashMap<String, Rgb>> {
        let mut tokens = HashMap::new();
        for line in contents.lines() {
            let Some(rest) = line.trim().strip_prefix('$') else {
                continue;
            };
            let Some((name, value)) = rest.split_once(':') else {
                continue;
            };
            let clean = value
                .split("//")
                .next()
                .unwrap_or(value)
                .split("/*")
                .next()
                .unwrap_or(value)
                .trim()
                .trim_end_matches(';')
                .trim_end_matches("!default")
                .trim();
            if let Some(rgb) = Rgb::parse(clean) {
                let key = normalize_token_key(name);
                if !key.is_empty() {
                    tokens.insert(key, rgb);
                }
            }
        }
        (!tokens.is_empty()).then_some(tokens)
    }

    pub(super) fn parse_css_tokens(
        contents: &str,
        base_dir: Option<&Path>,
        allow_imports: bool,
    ) -> Option<HashMap<String, Rgb>> {
        let mut tokens = HashMap::new();

        if allow_imports && let Some(dir) = base_dir {
            for import_path in extract_css_imports(contents, dir) {
                if let Ok(imported_contents) = std::fs::read_to_string(&import_path)
                    && let Some(imported_tokens) =
                        parse_css_tokens(&imported_contents, import_path.parent(), false)
                {
                    tokens.extend(imported_tokens);
                }
            }
        }

        let stripped = strip_css_comments(contents);
        for statement in stripped.split([';', '{', '}']) {
            let trimmed = statement.trim();
            if let Some(rest) = trimmed.strip_prefix("@define-color") {
                let mut parts = rest.split_whitespace();
                let Some(name) = parts.next() else {
                    continue;
                };
                let value = parts.collect::<Vec<_>>().join(" ");
                if let Some(rgb) = Rgb::parse(&value) {
                    let key = normalize_token_key(name);
                    if !key.is_empty() {
                        tokens.insert(key, rgb);
                    }
                }
            } else if let Some(rest) = trimmed.strip_prefix("--")
                && let Some((name, value)) = rest.split_once(':')
                && let Some(rgb) = Rgb::parse(value)
            {
                let key = normalize_token_key(name);
                if !key.is_empty() {
                    tokens.insert(key, rgb);
                }
            }
        }

        (!tokens.is_empty()).then_some(tokens)
    }

    fn extract_css_imports(contents: &str, base_dir: &Path) -> Vec<PathBuf> {
        let mut paths = Vec::new();
        for line in contents.lines() {
            let Some(rest) = line.trim().strip_prefix("@import") else {
                continue;
            };
            let rest = rest.trim().trim_end_matches(';').trim();
            let candidate = rest
                .strip_prefix("url(")
                .and_then(|inner| inner.strip_suffix(')'))
                .unwrap_or(rest)
                .trim()
                .trim_matches(['"', '\'']);
            if candidate.is_empty() || candidate.contains("://") {
                continue;
            }
            let path = Path::new(candidate);
            let resolved = if path.is_absolute() {
                path.to_path_buf()
            } else {
                base_dir.join(path)
            };
            if resolved.is_file() {
                paths.push(resolved);
            }
        }
        paths
    }

    fn strip_css_comments(contents: &str) -> String {
        let mut output = String::with_capacity(contents.len());
        let mut rest = contents;
        while let Some((before, after_open)) = rest.split_once("/*") {
            output.push_str(before);
            match after_open.split_once("*/") {
                Some((_, after_close)) => rest = after_close,
                None => return output,
            }
        }
        output.push_str(rest);
        output
    }

    fn normalize_token_key(raw: &str) -> String {
        let trimmed = raw.trim().trim_start_matches("--").trim_start_matches('$');
        let without_md = trimmed
            .strip_prefix("md-sys-color-")
            .or_else(|| trimmed.strip_prefix("md_sys_color_"))
            .or_else(|| trimmed.strip_prefix("m3-"))
            .or_else(|| trimmed.strip_prefix("m3_"))
            .or_else(|| trimmed.strip_prefix("m3"))
            .unwrap_or(trimmed);

        let mut normalized = String::with_capacity(without_md.len() + 4);
        let mut previous_was_lower = false;
        for ch in without_md.chars() {
            if ch == '-' || ch == '_' || ch == ' ' {
                if !normalized.ends_with('_') && !normalized.is_empty() {
                    normalized.push('_');
                }
                previous_was_lower = false;
            } else if ch.is_ascii_uppercase() {
                if previous_was_lower && !normalized.ends_with('_') {
                    normalized.push('_');
                }
                normalized.push(ch.to_ascii_lowercase());
                previous_was_lower = false;
            } else if ch.is_ascii_alphanumeric() {
                normalized.push(ch);
                previous_was_lower = ch.is_ascii_lowercase() || ch.is_ascii_digit();
            }
        }
        normalized.trim_matches('_').to_owned()
    }
}

#[cfg(all(test, target_os = "linux"))]
mod tests {
    use super::linux_sources::*;
    use super::*;

    #[test]
    fn parses_end4_quickshell_colors_json() {
        let json = r##"{
            "background": "#121318",
            "surface": "#121318",
            "surface_container_low": "#1a1b20",
            "surface_container": "#1e1f25",
            "surface_container_high": "#282a2f",
            "on_surface": "#e3e1e9",
            "primary": "#b4c5ff",
            "on_primary": "#1a2e60",
            "secondary_container": "#414659"
        }"##;
        let palette = MaterialPalette::from_tokens(&parse_json_tokens(json).unwrap()).unwrap();
        assert_eq!(palette.primary, Rgb::new(0xb4, 0xc5, 0xff));
        assert_eq!(palette.surface_container, Rgb::new(0x1e, 0x1f, 0x25));
        assert_eq!(palette.secondary_container, Rgb::new(0x41, 0x46, 0x59));
        assert!(!palette.is_light());
    }

    #[test]
    fn parses_matugen_nested_json_in_light_and_dark_modes() {
        let light_json = r##"{
            "mode": "light",
            "colors": {
                "surface": { "dark": "#101418", "light": "#f7f9ff" },
                "on_surface": { "dark": "#e0e2e8", "light": "#181c20" },
                "primary": { "dark": "#96ccf8", "light": "#28638a" },
                "on_primary": { "dark": "#00344f", "light": "#ffffff" }
            }
        }"##;
        let palette =
            MaterialPalette::from_tokens(&parse_json_tokens(light_json).unwrap()).unwrap();
        assert!(palette.is_light());
        assert_eq!(palette.primary, Rgb::new(0x28, 0x63, 0x8a));

        let default_json = r##"{
            "colors": {
                "surface": { "default": { "hex": "#131316" } },
                "primary": { "default": { "hex": "#c0c1ff" } },
                "on_surface": { "default": { "hex": "#e4e1e6" } }
            }
        }"##;
        let palette =
            MaterialPalette::from_tokens(&parse_json_tokens(default_json).unwrap()).unwrap();
        assert!(!palette.is_light());
        assert_eq!(palette.primary, Rgb::new(0xc0, 0xc1, 0xff));
    }

    #[test]
    fn parses_end4_ags_scss_and_gtk4_css() {
        let scss = r##"
            $m3surface: #141218;
            $m3surfaceContainer: #211f26;
            $m3onSurface: #e6e0e9;
            $m3primary: #d0bcff;
            $m3onPrimary: #381e72;
        "##;
        let palette = MaterialPalette::from_tokens(&parse_scss_tokens(scss).unwrap()).unwrap();
        assert_eq!(palette.primary, Rgb::new(0xd0, 0xbc, 0xff));
        assert_eq!(palette.surface_container, Rgb::new(0x21, 0x1f, 0x26));

        let css = r##"
            @define-color accent_bg_color #a8c7fa;
            @define-color accent_fg_color #062e6f;
            @define-color window_bg_color #111318;
            @define-color window_fg_color #e2e2e9;
            @define-color card_bg_color #1e2025;
        "##;
        let tokens = parse_css_tokens(css, None, false).unwrap();
        assert!(looks_like_complete_gtk_palette(&tokens));
        let palette = MaterialPalette::from_tokens(&tokens).unwrap();
        assert_eq!(palette.primary, Rgb::new(0xa8, 0xc7, 0xfa));
        assert_eq!(palette.surface_container, Rgb::new(0x1e, 0x20, 0x25));
    }

    #[test]
    fn ignores_incomplete_gtk_css_and_invalid_colors() {
        let partial = "@define-color accent_bg_color #ff0000;";
        let tokens = parse_css_tokens(partial, None, false).unwrap();
        assert!(!looks_like_complete_gtk_palette(&tokens));
        assert!(Rgb::parse("#123456; color: red").is_none());
        assert_eq!(Rgb::parse("#abc"), Some(Rgb::new(0xaa, 0xbb, 0xcc)));
    }
}
