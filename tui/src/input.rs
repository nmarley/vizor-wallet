//! Keyboard input handling: maps key events to state transitions.

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use crate::app::{App, ReceiveKind, Screen, SendField, SendStage, NAV_TABS};
use crate::mock::demo_network_profiles;
use crate::onboarding::{is_valid_word_count, BirthdayMode, PasswordField, Stage, WELCOME_ITEMS};

pub fn handle_key(app: &mut App, key: KeyEvent) {
    // Global quit on Ctrl-C regardless of screen.
    if key.modifiers.contains(KeyModifiers::CONTROL) && key.code == KeyCode::Char('c') {
        app.should_quit = true;
        return;
    }

    if app.screen == Screen::Onboarding {
        handle_onboarding(app, key);
        return;
    }

    if app.screen == Screen::Unlock {
        handle_unlock(app, key);
        return;
    }

    // Modal: tx detail overlay swallows input.
    if app.screen == Screen::Transactions && app.tx_detail_open {
        if matches!(key.code, KeyCode::Esc | KeyCode::Enter | KeyCode::Char('q')) {
            app.tx_detail_open = false;
        }
        return;
    }

    // Send editing captures most keys, so handle it before global shortcuts.
    if app.screen == Screen::Send && app.send_stage != SendStage::Sent {
        if handle_send(app, key) {
            return;
        }
    }

    // Global shortcuts (available on any unlocked non-editing screen).
    match key.code {
        KeyCode::Char('q') => {
            app.should_quit = true;
            return;
        }
        KeyCode::Char('l') => {
            app.lock();
            return;
        }
        KeyCode::Char(c @ '1'..='5') => {
            let idx = (c as u8 - b'1') as usize;
            app.goto(NAV_TABS[idx]);
            return;
        }
        KeyCode::Tab => {
            // Cycle tabs forward when not in an editing context.
            let cur = NAV_TABS.iter().position(|s| *s == app.screen).unwrap_or(0);
            app.goto(NAV_TABS[(cur + 1) % NAV_TABS.len()]);
            return;
        }
        _ => {}
    }

    match app.screen {
        Screen::Receive => handle_receive(app, key),
        Screen::Transactions => handle_transactions(app, key),
        Screen::Settings => handle_settings(app, key),
        _ => {}
    }
}

fn handle_onboarding(app: &mut App, key: KeyEvent) {
    match app.onboarding.stage.clone() {
        Stage::Welcome => handle_welcome(app, key),
        Stage::CreateSetPassword => handle_set_password(app, key, true),
        Stage::CreateShowSeed => handle_show_seed(app, key),
        Stage::CreateDone => {
            if key.code == KeyCode::Enter {
                app.finish_onboarding("Wallet created");
            }
        }
        Stage::ImportSetPassword => handle_set_password(app, key, false),
        Stage::ImportEnterSeed => handle_import_seed(app, key),
        Stage::ImportBirthday => handle_import_birthday(app, key),
        Stage::NetworkSelect => handle_network_select(app, key),
    }
}

fn handle_welcome(app: &mut App, key: KeyEvent) {
    let ob = &mut app.onboarding;
    match key.code {
        KeyCode::Up | KeyCode::Char('k') => {
            ob.welcome_selected = ob.welcome_selected.saturating_sub(1);
        }
        KeyCode::Down | KeyCode::Char('j') => {
            if ob.welcome_selected + 1 < WELCOME_ITEMS.len() {
                ob.welcome_selected += 1;
            }
        }
        KeyCode::Char('q') => app.should_quit = true,
        KeyCode::Enter => match ob.welcome_selected {
            0 => {
                ob.reset_flow_state();
                ob.stage = Stage::CreateSetPassword;
            }
            1 => {
                ob.reset_flow_state();
                ob.stage = Stage::ImportSetPassword;
            }
            2 => ob.stage = Stage::NetworkSelect,
            _ => app.should_quit = true,
        },
        _ => {}
    }
}

fn handle_set_password(app: &mut App, key: KeyEvent, create: bool) {
    let ob = &mut app.onboarding;
    match key.code {
        KeyCode::Esc => {
            ob.reset_flow_state();
            ob.stage = Stage::Welcome;
        }
        KeyCode::Tab | KeyCode::Up | KeyCode::Down => {
            ob.password_field = match ob.password_field {
                PasswordField::Password => PasswordField::Confirm,
                PasswordField::Confirm => PasswordField::Password,
            };
        }
        KeyCode::Enter => {
            if let Some(err) = ob.validate_password() {
                ob.password_error = Some(err);
            } else {
                ob.password_error = None;
                ob.stage = if create {
                    Stage::CreateShowSeed
                } else {
                    Stage::ImportEnterSeed
                };
            }
        }
        KeyCode::Backspace => match ob.password_field {
            PasswordField::Password => {
                ob.password.pop();
            }
            PasswordField::Confirm => {
                ob.confirm.pop();
            }
        },
        KeyCode::Char(c) => {
            // ASCII-only password policy.
            if c.is_ascii() && !c.is_control() {
                match ob.password_field {
                    PasswordField::Password => ob.password.push(c),
                    PasswordField::Confirm => ob.confirm.push(c),
                }
            }
        }
        _ => {}
    }
}

fn handle_show_seed(app: &mut App, key: KeyEvent) {
    let ob = &mut app.onboarding;
    match key.code {
        KeyCode::Esc => {
            ob.stage = Stage::CreateSetPassword;
        }
        KeyCode::Char('r') => ob.seed_revealed = !ob.seed_revealed,
        KeyCode::Char('c') => {
            // Real clipboard wiring (OSC52 + arboard) lands with wallet-core.
            app.status = Some("Recovery phrase copied to clipboard".to_string());
        }
        KeyCode::Char(' ') => ob.seed_acknowledged = !ob.seed_acknowledged,
        KeyCode::Enter => {
            if ob.seed_acknowledged {
                ob.stage = Stage::CreateDone;
            } else {
                app.status = Some("Acknowledge you've saved the phrase first".to_string());
            }
        }
        _ => {}
    }
}

fn handle_import_seed(app: &mut App, key: KeyEvent) {
    let ob = &mut app.onboarding;
    match key.code {
        KeyCode::Esc => {
            ob.stage = Stage::ImportSetPassword;
        }
        KeyCode::Enter => {
            if is_valid_word_count(&ob.import_seed) {
                ob.stage = Stage::ImportBirthday;
            } else {
                app.status = Some("Enter a valid 12/15/18/21/24-word phrase".to_string());
            }
        }
        KeyCode::Backspace => {
            ob.import_seed.pop();
        }
        KeyCode::Char(c) => {
            // Liberal entry: letters and spaces; normalize to lowercase.
            if c == ' ' || c.is_ascii_alphabetic() {
                ob.import_seed.push(c.to_ascii_lowercase());
            }
        }
        _ => {}
    }
}

fn handle_import_birthday(app: &mut App, key: KeyEvent) {
    let ob = &mut app.onboarding;
    match key.code {
        KeyCode::Esc => ob.stage = Stage::ImportEnterSeed,
        KeyCode::Up | KeyCode::Char('k') => {
            ob.birthday_mode = match ob.birthday_mode {
                BirthdayMode::CurrentTip => BirthdayMode::CurrentTip,
                BirthdayMode::Custom => BirthdayMode::CurrentTip,
                BirthdayMode::Unknown => BirthdayMode::Custom,
            };
        }
        KeyCode::Down | KeyCode::Char('j') => {
            ob.birthday_mode = match ob.birthday_mode {
                BirthdayMode::CurrentTip => BirthdayMode::Custom,
                BirthdayMode::Custom => BirthdayMode::Unknown,
                BirthdayMode::Unknown => BirthdayMode::Unknown,
            };
        }
        KeyCode::Enter => {
            app.finish_onboarding("Wallet imported");
        }
        KeyCode::Backspace => {
            if ob.birthday_mode == BirthdayMode::Custom {
                ob.birthday_input.pop();
            }
        }
        KeyCode::Char(c) => {
            if ob.birthday_mode == BirthdayMode::Custom && c.is_ascii_digit() {
                ob.birthday_input.push(c);
            }
        }
        _ => {}
    }
}

fn handle_network_select(app: &mut App, key: KeyEvent) {
    let ob = &mut app.onboarding;
    let count = demo_network_profiles().len();
    match key.code {
        KeyCode::Esc => ob.stage = Stage::Welcome,
        KeyCode::Up | KeyCode::Char('k') => {
            ob.network_selected = ob.network_selected.saturating_sub(1);
        }
        KeyCode::Down | KeyCode::Char('j') => {
            if ob.network_selected + 1 < count {
                ob.network_selected += 1;
            }
        }
        KeyCode::Enter => {
            let profiles = demo_network_profiles();
            let name = profiles[ob.network_selected].name.clone();
            ob.stage = Stage::Welcome;
            app.status = Some(format!("Network set to {name}"));
        }
        _ => {}
    }
}

fn handle_unlock(app: &mut App, key: KeyEvent) {
    match key.code {
        KeyCode::Esc => app.should_quit = true,
        KeyCode::Enter => app.try_unlock(),
        KeyCode::Backspace => {
            app.password_input.pop();
        }
        KeyCode::Char(c) => {
            // ASCII-only password policy, matching the desktop app.
            if c.is_ascii() && !c.is_control() {
                app.password_input.push(c);
            }
        }
        _ => {}
    }
}

fn handle_receive(app: &mut App, key: KeyEvent) {
    match key.code {
        KeyCode::Char('t') => {
            app.receive_kind = match app.receive_kind {
                ReceiveKind::Unified => ReceiveKind::Transparent,
                ReceiveKind::Transparent => ReceiveKind::Unified,
            };
        }
        KeyCode::Char('c') => {
            app.status = Some("Address copied to clipboard".to_string());
        }
        KeyCode::Char('n') => {
            app.status = Some("New address generated".to_string());
        }
        _ => {}
    }
}

fn handle_transactions(app: &mut App, key: KeyEvent) {
    let len = app.wallet.txs.len();
    if len == 0 {
        return;
    }
    match key.code {
        KeyCode::Up | KeyCode::Char('k') => {
            app.tx_selected = app.tx_selected.saturating_sub(1);
        }
        KeyCode::Down | KeyCode::Char('j') => {
            if app.tx_selected + 1 < len {
                app.tx_selected += 1;
            }
        }
        KeyCode::Enter => app.tx_detail_open = true,
        _ => {}
    }
}

fn handle_settings(app: &mut App, key: KeyEvent) {
    match key.code {
        KeyCode::Up | KeyCode::Char('k') => {
            app.settings_selected = app.settings_selected.saturating_sub(1);
        }
        KeyCode::Down | KeyCode::Char('j') => {
            if app.settings_selected + 1 < 4 {
                app.settings_selected += 1;
            }
        }
        KeyCode::Enter => match app.settings_selected {
            2 => app.lock(),
            3 => {
                app.status = Some("Reset requires confirmation (not wired in skeleton)".to_string())
            }
            _ => app.status = Some("Editing not wired in skeleton".to_string()),
        },
        _ => {}
    }
}

/// Returns true if the key was consumed by the send flow.
fn handle_send(app: &mut App, key: KeyEvent) -> bool {
    match app.send_stage {
        SendStage::Confirming => {
            match key.code {
                KeyCode::Char('y') => {
                    app.send_stage = SendStage::Sent;
                    app.status = Some("Transaction broadcast".to_string());
                }
                KeyCode::Char('n') | KeyCode::Esc => {
                    app.send_stage = SendStage::Editing;
                }
                _ => {}
            }
            true
        }
        SendStage::Editing => {
            match key.code {
                KeyCode::Tab | KeyCode::Up | KeyCode::Down => {
                    app.send_field = match app.send_field {
                        SendField::Address => SendField::Amount,
                        SendField::Amount => SendField::Address,
                    };
                    true
                }
                KeyCode::Enter => {
                    if !app.send_address.is_empty() && !app.send_amount.is_empty() {
                        app.send_stage = SendStage::Confirming;
                    } else {
                        app.status = Some("Enter an address and amount first".to_string());
                    }
                    true
                }
                KeyCode::Backspace => {
                    match app.send_field {
                        SendField::Address => {
                            app.send_address.pop();
                        }
                        SendField::Amount => {
                            app.send_amount.pop();
                        }
                    }
                    true
                }
                KeyCode::Char(c) => {
                    match app.send_field {
                        SendField::Address => {
                            if c.is_ascii() && !c.is_control() {
                                app.send_address.push(c);
                            }
                        }
                        SendField::Amount => {
                            // Integer-only-ish amount entry for the skeleton.
                            if c.is_ascii_digit() || c == '.' {
                                app.send_amount.push(c);
                            }
                        }
                    }
                    true
                }
                _ => false,
            }
        }
        SendStage::Sent => {
            if key.code == KeyCode::Enter {
                app.send_stage = SendStage::Editing;
                app.send_address.clear();
                app.send_amount.clear();
                app.goto(Screen::Home);
            }
            true
        }
    }
}
