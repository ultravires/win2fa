slint::include_modules!();

mod core;
mod platform;
mod features;
mod settings;

use crate::core::totp::TotpGenerator;
use crate::platform::clipboard::set_clipboard_text;
use crate::platform::storage::{decrypt_data, encrypt_data};
use crate::features::qr_scanner::scan_qr_from_screen;
use crate::settings::{AppSettings, Language, ThemeSetting};
use slint::{Model, ModelRc, VecModel};
use std::rc::Rc;
use std::time::{SystemTime, UNIX_EPOCH};
use serde::{Deserialize, Serialize};
use anyhow::{Context, Result};
use std::fs;

const TAU: f32 = std::f32::consts::TAU;

fn language_index(lang: Language) -> i32 {
    match lang {
        Language::ZhCn => 0,
        Language::ZhTw => 1,
        Language::En => 2,
    }
}

fn language_from_index(i: i32) -> Language {
    match i {
        0 => Language::ZhCn,
        1 => Language::ZhTw,
        _ => Language::En,
    }
}

fn ui_strings_for(lang: Language) -> UiStrings {
    match lang {
        Language::ZhCn => UiStrings {
            search_placeholder: "搜索令牌".into(),
            settings_title: "设置".into(),
            theme_label: "主题".into(),
            theme_follow_system: "跟随系统".into(),
            theme_light: "亮色".into(),
            theme_dark: "暗色".into(),
            language_label: "语言".into(),
            lang_zh_cn: "简体中文".into(),
            lang_zh_tw: "繁體中文".into(),
            lang_en: "English".into(),
        },
        Language::ZhTw => UiStrings {
            search_placeholder: "搜尋令牌".into(),
            settings_title: "設定".into(),
            theme_label: "主題".into(),
            theme_follow_system: "跟隨系統".into(),
            theme_light: "亮色".into(),
            theme_dark: "暗色".into(),
            language_label: "語言".into(),
            lang_zh_cn: "簡體中文".into(),
            lang_zh_tw: "繁體中文".into(),
            lang_en: "English".into(),
        },
        Language::En => UiStrings {
            search_placeholder: "Search tokens".into(),
            settings_title: "Settings".into(),
            theme_label: "Theme".into(),
            theme_follow_system: "Follow system".into(),
            theme_light: "Light".into(),
            theme_dark: "Dark".into(),
            language_label: "Language".into(),
            lang_zh_cn: "Simplified Chinese".into(),
            lang_zh_tw: "Traditional Chinese".into(),
            lang_en: "English".into(),
        },
    }
}

#[derive(Serialize, Deserialize, Clone, Debug)]
struct TokenData {
    id: String,
    name: String,
    issuer: String,
    secret: String,
    digits: u32,
}

struct AppState {
    tokens: Vec<TokenData>,
    search: String,
}

impl AppState {
    fn load() -> Result<Self> {
        let path = "tokens.enc";
        if !fs::metadata(path).is_ok() {
            return Ok(Self {
                tokens: vec![],
                search: String::new(),
            });
        }
        let encrypted = fs::read(path).context("Failed to read tokens.enc")?;
        let decrypted = decrypt_data(&encrypted).context("Failed to decrypt tokens")?;
        let tokens: Vec<TokenData> =
            serde_json::from_slice(&decrypted).context("Failed to parse token JSON")?;
        Ok(Self {
            tokens,
            search: String::new(),
        })
    }

    fn save(&self) -> Result<()> {
        let data = serde_json::to_vec(&self.tokens).context("Failed to serialize tokens")?;
        let encrypted = encrypt_data(&data).context("Failed to encrypt tokens")?;
        fs::write("tokens.enc", encrypted).context("Failed to write tokens.enc")?;
        Ok(())
    }
}

fn get_current_time() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs()
}

fn format_code_digits(s: &str) -> String {
    if s.len() == 6 {
        format!("{} {}", &s[..3], &s[3..])
    } else {
        s.to_string()
    }
}

/// 设计图一：头像为浅色圆形底，按服务名稳定取色
fn pastel_icon_bg(issuer: &str, name: &str) -> (u8, u8, u8) {
    let key = if issuer.is_empty() { name } else { issuer };
    let h: u32 = key.bytes().fold(0u32, |a, b| a.wrapping_add(b as u32));
    let p: &[(u8, u8, u8)] = &[
        (239, 245, 251),
        (230, 245, 234),
        (243, 237, 255),
        (242, 242, 242),
        (255, 249, 230),
    ];
    p[(h as usize) % p.len()]
}

fn icon_glyph(issuer: &str, name: &str) -> String {
    let i = issuer.to_lowercase();
    if i.contains("github") {
        return "</>".to_string();
    }
    if i.contains("nvidia") || i.contains("英伟达") {
        return "▣".to_string();
    }
    if i.contains("google") {
        return "◎".to_string();
    }
    if i.contains("figma") {
        return "◐".to_string();
    }
    icon_char(name)
}

fn title_and_account(issuer: &str, name: &str) -> (String, String) {
    if issuer.trim().is_empty() {
        (name.to_string(), String::new())
    } else {
        (issuer.to_string(), name.to_string())
    }
}

fn icon_char(name: &str) -> String {
    name.chars()
        .next()
        .map(|c| c.to_uppercase().to_string())
        .unwrap_or_else(|| "?".to_string())
}

/// SVG 弧线路径（viewBox 44×44，从顶部顺时针，表示「剩余时间」比例 `progress`）
fn timer_path_svg(progress: f32) -> String {
    let cx = 22.0_f32;
    let cy = 22.0_f32;
    let r = 18.0_f32;
    let p = progress.clamp(0.0, 1.0);
    if p >= 0.999 {
        return "M 22 4 A 18 18 0 1 1 21.99 4".to_string();
    }
    if p <= 0.001 {
        return "M 22 4 L 22 4".to_string();
    }
    let t = TAU * p;
    let x0 = cx + r * 0.0_f32.sin();
    let y0 = cy - r * 0.0_f32.cos();
    let x1 = cx + r * t.sin();
    let y1 = cy - r * t.cos();
    let large_arc = if p > 0.5 { 1 } else { 0 };
    format!(
        "M {:.2} {:.2} A {:.2} {:.2} 0 {} 1 {:.2} {:.2}",
        x0, y0, r, r, large_arc, x1, y1
    )
}

fn filtered_indices(state: &AppState) -> Vec<usize> {
    let q = state.search.trim().to_lowercase();
    if q.is_empty() {
        return (0..state.tokens.len()).collect();
    }
    state
        .tokens
        .iter()
        .enumerate()
        .filter(|(_, t)| {
            t.name.to_lowercase().contains(&q) || t.issuer.to_lowercase().contains(&q)
        })
        .map(|(i, _)| i)
        .collect()
}

fn main() -> Result<()> {
    let app_settings = AppSettings::load();
    let ui = AppWindow::new().context("Failed to create Slint window")?;
    ui.set_theme_preference(app_settings.theme.to_color_scheme());
    ui.set_ui_text(ui_strings_for(app_settings.language));
    ui.set_language_index(language_index(app_settings.language));
    let state = Rc::new(std::cell::RefCell::new(AppState::load()?));

    let token_model = Rc::new(VecModel::<TokenEntry>::default());
    ui.set_tokens(ModelRc::from(token_model.clone()));

    let list_sig = Rc::new(std::cell::RefCell::new(String::new()));

    let update_ui = {
        let ui_weak = ui.as_weak();
        let state = state.clone();
        let token_model = token_model.clone();
        let list_sig = list_sig.clone();
        move || {
            let Some(_ui) = ui_weak.upgrade() else {
                return;
            };
            let state = state.borrow();
            let now = get_current_time();
            let elapsed = (now % 30) as f32;
            let progress = 1.0 - elapsed / 30.0;
            let seconds_left = (30 - (now % 30)) as i32;
            let seconds_left = if seconds_left == 0 { 30 } else { seconds_left };

            let indices = filtered_indices(&state);
            let sig: String = indices
                .iter()
                .map(|&i| state.tokens[i].id.as_str())
                .collect::<Vec<_>>()
                .join("\0");
            if sig != *list_sig.borrow() {
                *list_sig.borrow_mut() = sig.clone();
                token_model.set_vec(
                    indices
                        .iter()
                        .map(|&i| {
                            let t = &state.tokens[i];
                            let (r, g, b) = pastel_icon_bg(&t.issuer, &t.name);
                            let (title_text, account_paren) =
                                title_and_account(&t.issuer, &t.name);
                            TokenEntry {
                                id: t.id.clone().into(),
                                name: t.name.clone().into(),
                                issuer: t.issuer.clone().into(),
                                code: "".into(),
                                code_fmt: "".into(),
                                next_code_fmt: "".into(),
                                progress: 0.0,
                                seconds_left: 30,
                                timer_path: "M 22 4 L 22 4".into(),
                                icon_r: r as i32,
                                icon_g: g as i32,
                                icon_b: b as i32,
                                icon_glyph: icon_glyph(&t.issuer, &t.name).into(),
                                title_text: title_text.into(),
                                account_paren: account_paren.into(),
                            }
                        })
                        .collect::<Vec<_>>(),
                );
            }

            for (row, &idx) in indices.iter().enumerate() {
                let t_data = &state.tokens[idx];
                if let Some(mut entry) = token_model.row_data(row) {
                    let secret = base32::decode(
                        base32::Alphabet::Rfc4648 { padding: true },
                        &t_data.secret,
                    );
                    if let Some(s) = secret {
                        let generator = TotpGenerator::new(s, t_data.digits);
                        if let Ok(code) = generator.generate(now) {
                            entry.code = code.clone().into();
                            entry.code_fmt = format_code_digits(&code).into();
                        }
                        let counter = now / 30;
                        let next_ts = (counter + 1) * 30;
                        if let Ok(next) = generator.generate(next_ts) {
                            entry.next_code_fmt = format_code_digits(&next).into();
                        }
                    }
                    entry.progress = progress;
                    entry.seconds_left = seconds_left;
                    entry.timer_path = timer_path_svg(progress).into();
                    token_model.set_row_data(row, entry);
                }
            }
        }
    };

    update_ui();

    let timer = slint::Timer::default();
    timer.start(
        slint::TimerMode::Repeated,
        std::time::Duration::from_millis(500),
        update_ui.clone(),
    );

    let state_s = state.clone();
    let update_ui_scan = update_ui.clone();
    ui.on_scan_qr_clicked(move || {
        match scan_qr_from_screen() {
            Ok(uri) => {
                if let Ok(url) = url::Url::parse(&uri) {
                    let secret = url
                        .query_pairs()
                        .find(|(k, _)| k == "secret")
                        .map(|(_, v)| v.to_string());
                    let issuer = url
                        .query_pairs()
                        .find(|(k, _)| k == "issuer")
                        .map(|(_, v)| v.to_string())
                        .unwrap_or_else(|| "Unknown".to_string());
                    let name = url.path().trim_start_matches('/').to_string();

                    if let Some(s) = secret {
                        let mut state = state_s.borrow_mut();
                        state.tokens.push(TokenData {
                            id: uuid::Uuid::new_v4().to_string(),
                            name,
                            issuer,
                            secret: s,
                            digits: 6,
                        });
                        let _ = state.save();
                    }
                }
            }
            Err(e) => eprintln!("Scan failed: {:?}", e),
        }
        update_ui_scan();
    });

    let state_copy = state.clone();
    ui.on_copy_token(move |id| {
        let id = id.to_string();
        let code = {
            let state = state_copy.borrow();
            let now = get_current_time();
            state.tokens.iter().find(|t| t.id == id).and_then(|t| {
                let secret =
                    base32::decode(base32::Alphabet::Rfc4648 { padding: true }, &t.secret)?;
                let generator = TotpGenerator::new(secret, t.digits);
                generator.generate(now).ok()
            })
        };
        if let Some(c) = code {
            if set_clipboard_text(&c).is_err() {
                eprintln!("Clipboard failed");
            }
        }
    });

    let state_next = state.clone();
    ui.on_copy_next_token(move |id| {
        let id = id.to_string();
        let code = {
            let state = state_next.borrow();
            let now = get_current_time();
            let counter = now / 30;
            let next_ts = (counter + 1) * 30;
            state.tokens.iter().find(|t| t.id == id).and_then(|t| {
                let secret =
                    base32::decode(base32::Alphabet::Rfc4648 { padding: true }, &t.secret)?;
                let generator = TotpGenerator::new(secret, t.digits);
                generator.generate(next_ts).ok()
            })
        };
        if let Some(c) = code {
            if set_clipboard_text(&c).is_err() {
                eprintln!("Clipboard failed");
            }
        }
    });

    let state_d = state.clone();
    let update_ui_del = update_ui.clone();
    ui.on_delete_token(move |id| {
        let mut state = state_d.borrow_mut();
        state.tokens.retain(|t| t.id != id.as_str());
        let _ = state.save();
        update_ui_del();
    });

    ui.on_add_manual_clicked(|| {
        println!("Manual add clicked (To be implemented)");
    });

    let settings_save = Rc::new(std::cell::RefCell::new(app_settings));
    let settings_save_theme = settings_save.clone();
    let ui_weak_theme = ui.as_weak();
    ui.on_theme_changed(move || {
        let Some(ui) = ui_weak_theme.upgrade() else {
            return;
        };
        let mut s = settings_save_theme.borrow_mut();
        s.theme = ThemeSetting::from_color_scheme(ui.get_theme_preference());
        let _ = s.save();
    });

    let settings_save_lang = settings_save.clone();
    let ui_weak_lang = ui.as_weak();
    ui.on_language_changed(move |idx| {
        let lang = language_from_index(idx);
        {
            let mut s = settings_save_lang.borrow_mut();
            s.language = lang;
            let _ = s.save();
        }
        if let Some(ui) = ui_weak_lang.upgrade() {
            ui.set_ui_text(ui_strings_for(lang));
            ui.set_language_index(idx);
        }
    });

    let ui_weak_settings = ui.as_weak();
    ui.on_settings_clicked(move || {
        if let Some(ui) = ui_weak_settings.upgrade() {
            ui.set_settings_visible(true);
        }
    });

    let state_search = state.clone();
    let update_ui_search = update_ui.clone();
    ui.on_search_changed(move |_s| {
        let mut st = state_search.borrow_mut();
        st.search = _s.to_string();
        drop(st);
        update_ui_search();
    });

    ui.run().map_err(|e| anyhow::anyhow!(e))
}
