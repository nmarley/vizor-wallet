//! Keyboard input handling: maps key events to state transitions.

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use crate::app::{App, ReceiveKind, Screen, SendField, SendStage, NAV_TABS};

pub fn handle_key(app: &mut App, key: KeyEvent) {
    // Global quit on Ctrl-C regardless of screen.
    if key.modifiers.contains(KeyModifiers::CONTROL) && key.code == KeyCode::Char('c') {
        app.should_quit = true;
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
