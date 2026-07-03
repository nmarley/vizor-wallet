//! All rendering for the skeleton spike. Kept in one module so the visual
//! language (colors, spacing, framing) is easy to iterate on in one place.

use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, BorderType, Borders, Clear, Gauge, Padding, Paragraph, Wrap},
    Frame,
};

use crate::app::{App, ReceiveKind, Screen, SendField, SendStage, NAV_TABS};
use crate::mock::{demo_mnemonic_words, demo_network_profiles, format_zec, TxDirection};
use crate::onboarding::{
    is_valid_word_count, word_count, BirthdayMode, Onboarding, PasswordField, Stage, WELCOME_ITEMS,
};

const ACCENT: Color = Color::Rgb(240, 180, 40); // Zcash gold
const DIM: Color = Color::Rgb(120, 120, 130);
const GREEN: Color = Color::Rgb(90, 200, 120);
const RED: Color = Color::Rgb(230, 110, 100);
const PANEL_BORDER: Color = Color::Rgb(70, 70, 82);

pub fn draw(f: &mut Frame, app: &App) {
    if app.screen == Screen::Onboarding {
        draw_onboarding(f, app, f.area());
        return;
    }

    if app.screen == Screen::Unlock {
        draw_unlock(f, app, f.area());
        return;
    }

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3), // header
            Constraint::Min(0),    // body
            Constraint::Length(3), // nav
            Constraint::Length(1), // status line
        ])
        .split(f.area());

    draw_header(f, app, chunks[0]);

    match app.screen {
        Screen::Home => draw_home(f, app, chunks[1]),
        Screen::Receive => draw_receive(f, app, chunks[1]),
        Screen::Send => draw_send(f, app, chunks[1]),
        Screen::Transactions => draw_transactions(f, app, chunks[1]),
        Screen::Settings => draw_settings(f, app, chunks[1]),
        Screen::Unlock | Screen::Onboarding => {}
    }

    draw_nav(f, app, chunks[2]);
    draw_status(f, app, chunks[3]);

    if app.screen == Screen::Transactions && app.tx_detail_open {
        draw_tx_detail(f, app);
    }
}

fn panel(title: &str) -> Block<'_> {
    Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(PANEL_BORDER))
        .title(Span::styled(
            format!(" {title} "),
            Style::default().fg(ACCENT).add_modifier(Modifier::BOLD),
        ))
        .padding(Padding::horizontal(1))
}

fn draw_header(f: &mut Frame, app: &App, area: Rect) {
    let sync = &app.wallet.sync;
    let sync_label = if sync.syncing {
        format!(
            "syncing {:.0}%  {} / {}",
            sync.percent * 100.0,
            sync.scanned_height,
            sync.chain_tip
        )
    } else {
        format!("synced  {}", sync.chain_tip)
    };

    let dot = if sync.syncing { "◐" } else { "●" };
    let dot_color = if sync.syncing { ACCENT } else { GREEN };

    let block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(PANEL_BORDER));
    let inner = block.inner(area);
    f.render_widget(block, area);

    let cols = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Min(0), Constraint::Length(38)])
        .split(inner);

    let left = Line::from(vec![
        Span::styled(
            "VIZOR",
            Style::default().fg(ACCENT).add_modifier(Modifier::BOLD),
        ),
        Span::styled("  Zcash wallet", Style::default().fg(DIM)),
    ]);
    f.render_widget(Paragraph::new(left), cols[0]);

    let right = Line::from(vec![
        Span::styled(format!("{dot} "), Style::default().fg(dot_color)),
        Span::styled(sync_label, Style::default().fg(DIM)),
    ]);
    f.render_widget(Paragraph::new(right).alignment(Alignment::Right), cols[1]);
}

fn draw_home(f: &mut Frame, app: &App, area: Rect) {
    let rows = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(6), // balance
            Constraint::Length(3), // sync gauge
            Constraint::Min(0),    // recent tx
        ])
        .split(area);

    // Balance panel
    let acct = &app.wallet.account;
    let total = acct.shielded_zatoshi + acct.transparent_zatoshi;
    let bal_block = panel("Balance");
    let bal_inner = bal_block.inner(rows[0]);
    f.render_widget(bal_block, rows[0]);

    let bal_lines = vec![
        Line::from(vec![Span::styled(
            format_zec(total),
            Style::default()
                .fg(Color::White)
                .add_modifier(Modifier::BOLD),
        )]),
        Line::from(vec![
            Span::styled("shielded  ", Style::default().fg(DIM)),
            Span::styled(
                format_zec(acct.shielded_zatoshi),
                Style::default().fg(GREEN),
            ),
            Span::styled("    transparent  ", Style::default().fg(DIM)),
            Span::styled(
                format_zec(acct.transparent_zatoshi),
                Style::default().fg(ACCENT),
            ),
        ]),
    ];
    f.render_widget(Paragraph::new(bal_lines), bal_inner);

    // Sync gauge
    let sync = &app.wallet.sync;
    let gauge = Gauge::default()
        .block(panel("Sync"))
        .gauge_style(Style::default().fg(ACCENT))
        .ratio(sync.percent.clamp(0.0, 1.0))
        .label(format!("{:.0}%", sync.percent * 100.0));
    f.render_widget(gauge, rows[1]);

    // Recent transactions
    let tx_block = panel("Recent activity");
    let tx_inner = tx_block.inner(rows[2]);
    f.render_widget(tx_block, rows[2]);
    render_tx_list(f, app, tx_inner, false);
}

fn render_tx_list(f: &mut Frame, app: &App, area: Rect, selectable: bool) {
    let mut lines: Vec<Line> = Vec::new();
    for (i, tx) in app.wallet.txs.iter().enumerate() {
        let selected = selectable && i == app.tx_selected;
        let (arrow, color, sign) = match tx.direction {
            TxDirection::Received => ("recv", GREEN, "+"),
            TxDirection::Sent => ("sent", RED, "-"),
        };
        let pending = if tx.confirmations < 10 {
            "  (pending)"
        } else {
            ""
        };
        let marker = if selected { "› " } else { "  " };
        let base = if selected {
            Style::default().add_modifier(Modifier::BOLD)
        } else {
            Style::default()
        };
        lines.push(Line::from(vec![
            Span::styled(marker, Style::default().fg(ACCENT)),
            Span::styled(format!("{arrow}  "), base.fg(color)),
            Span::styled(
                format!("{sign}{:<12}", format_zec(tx.zatoshi)),
                base.fg(Color::White),
            ),
            Span::styled(format!("{}  ", tx.timestamp), base.fg(DIM)),
            Span::styled(pending, Style::default().fg(ACCENT)),
        ]));
    }
    if lines.is_empty() {
        lines.push(Line::from(Span::styled(
            "No transactions yet",
            Style::default().fg(DIM),
        )));
    }
    f.render_widget(Paragraph::new(lines), area);
}

fn draw_receive(f: &mut Frame, app: &App, area: Rect) {
    let acct = &app.wallet.account;
    let (label, address, other) = match app.receive_kind {
        ReceiveKind::Unified => ("Unified address", &acct.unified_address, "transparent"),
        ReceiveKind::Transparent => ("Transparent address", &acct.transparent_address, "unified"),
    };

    let block = panel("Receive");
    let inner = block.inner(area);
    f.render_widget(block, area);

    let rows = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(2),
            Constraint::Length(9), // qr placeholder
            Constraint::Min(0),
        ])
        .split(inner);

    f.render_widget(
        Paragraph::new(Line::from(Span::styled(
            label,
            Style::default().fg(ACCENT).add_modifier(Modifier::BOLD),
        ))),
        rows[0],
    );

    // QR placeholder block (real QR renders in Stage 4)
    let qr = Paragraph::new(vec![
        Line::from(Span::styled("  ▛▀▀▜  ▛▀▜ ▛▀▀▜  ", Style::default().fg(DIM))),
        Line::from(Span::styled("  ▌▓▓▐  ▌▓▐ ▌▓▓▐  ", Style::default().fg(DIM))),
        Line::from(Span::styled("  ▙▄▄▟  ▙▄▟ ▙▄▄▟  ", Style::default().fg(DIM))),
        Line::from(Span::styled("  (QR placeholder)", Style::default().fg(DIM))),
    ])
    .alignment(Alignment::Center);
    f.render_widget(qr, rows[1]);

    let addr = Paragraph::new(vec![
        Line::from(Span::styled(
            address.as_str(),
            Style::default().fg(Color::White),
        )),
        Line::from(""),
        Line::from(vec![
            Span::styled("[c] ", Style::default().fg(ACCENT)),
            Span::styled("copy    ", Style::default().fg(DIM)),
            Span::styled("[t] ", Style::default().fg(ACCENT)),
            Span::styled(
                format!("show {other} address    "),
                Style::default().fg(DIM),
            ),
            Span::styled("[n] ", Style::default().fg(ACCENT)),
            Span::styled("new address", Style::default().fg(DIM)),
        ]),
    ])
    .wrap(Wrap { trim: true });
    f.render_widget(addr, rows[2]);
}

fn draw_send(f: &mut Frame, app: &App, area: Rect) {
    let block = panel("Send");
    let inner = block.inner(area);
    f.render_widget(block, area);

    match app.send_stage {
        SendStage::Sent => {
            let msg = Paragraph::new(vec![
                Line::from(Span::styled(
                    "✓ Transaction broadcast",
                    Style::default().fg(GREEN).add_modifier(Modifier::BOLD),
                )),
                Line::from(""),
                Line::from(Span::styled(
                    format!("Sent {} to", format_zec(parse_amount(&app.send_amount))),
                    Style::default().fg(Color::White),
                )),
                Line::from(Span::styled(
                    app.send_address.clone(),
                    Style::default().fg(DIM),
                )),
                Line::from(""),
                Line::from(vec![
                    Span::styled("[enter] ", Style::default().fg(ACCENT)),
                    Span::styled("done", Style::default().fg(DIM)),
                ]),
            ]);
            f.render_widget(msg, inner);
            return;
        }
        _ => {}
    }

    let rows = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3), // address
            Constraint::Length(3), // amount
            Constraint::Length(3), // fee
            Constraint::Min(0),    // help / confirm
        ])
        .split(inner);

    let addr_active = app.send_field == SendField::Address && app.send_stage == SendStage::Editing;
    let amt_active = app.send_field == SendField::Amount && app.send_stage == SendStage::Editing;

    f.render_widget(field("To address", &app.send_address, addr_active), rows[0]);
    f.render_widget(field("Amount (ZEC)", &app.send_amount, amt_active), rows[1]);

    let fee = Paragraph::new(Line::from(vec![
        Span::styled("Estimated fee  ", Style::default().fg(DIM)),
        Span::styled(format_zec(15_000), Style::default().fg(Color::White)),
    ]))
    .block(
        Block::default()
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .border_style(Style::default().fg(PANEL_BORDER))
            .padding(Padding::horizontal(1)),
    );
    f.render_widget(fee, rows[2]);

    if app.send_stage == SendStage::Confirming {
        let confirm = Paragraph::new(vec![
            Line::from(Span::styled(
                "Confirm send?",
                Style::default().fg(ACCENT).add_modifier(Modifier::BOLD),
            )),
            Line::from(""),
            Line::from(vec![
                Span::styled("[y] ", Style::default().fg(GREEN)),
                Span::styled("broadcast    ", Style::default().fg(DIM)),
                Span::styled("[n] ", Style::default().fg(RED)),
                Span::styled("cancel", Style::default().fg(DIM)),
            ]),
        ]);
        f.render_widget(confirm, rows[3]);
    } else {
        let help = Paragraph::new(Line::from(vec![
            Span::styled("[tab] ", Style::default().fg(ACCENT)),
            Span::styled("switch field    ", Style::default().fg(DIM)),
            Span::styled("[enter] ", Style::default().fg(ACCENT)),
            Span::styled("review", Style::default().fg(DIM)),
        ]));
        f.render_widget(help, rows[3]);
    }
}

fn field<'a>(label: &'a str, value: &'a str, active: bool) -> Paragraph<'a> {
    let border = if active { ACCENT } else { PANEL_BORDER };
    let caret = if active { "▏" } else { "" };
    Paragraph::new(Line::from(vec![
        Span::styled(value, Style::default().fg(Color::White)),
        Span::styled(caret, Style::default().fg(ACCENT)),
    ]))
    .block(
        Block::default()
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .border_style(Style::default().fg(border))
            .title(Span::styled(
                format!(" {label} "),
                Style::default().fg(if active { ACCENT } else { DIM }),
            ))
            .padding(Padding::horizontal(1)),
    )
}

fn draw_transactions(f: &mut Frame, app: &App, area: Rect) {
    let block = panel("Transactions");
    let inner = block.inner(area);
    f.render_widget(block, area);
    render_tx_list(f, app, inner, true);
}

fn draw_tx_detail(f: &mut Frame, app: &App) {
    let area = centered_rect(70, 60, f.area());
    f.render_widget(Clear, area);
    let tx = &app.wallet.txs[app.tx_selected];
    let (dir, color) = match tx.direction {
        TxDirection::Received => ("Received", GREEN),
        TxDirection::Sent => ("Sent", RED),
    };
    let lines = vec![
        Line::from(vec![
            Span::styled(dir, Style::default().fg(color).add_modifier(Modifier::BOLD)),
            Span::styled(
                format!("  {}", format_zec(tx.zatoshi)),
                Style::default().fg(Color::White),
            ),
        ]),
        Line::from(""),
        detail_row("When", &tx.timestamp),
        detail_row("Confirmations", &tx.confirmations.to_string()),
        detail_row("Counterparty", &tx.counterparty),
        detail_row("Memo", tx.memo.as_deref().unwrap_or("(none)")),
        Line::from(""),
        Line::from(Span::styled("Transaction ID", Style::default().fg(DIM))),
        Line::from(Span::styled(
            tx.txid.as_str(),
            Style::default().fg(Color::White),
        )),
        Line::from(""),
        Line::from(vec![
            Span::styled("[esc] ", Style::default().fg(ACCENT)),
            Span::styled("close", Style::default().fg(DIM)),
        ]),
    ];
    let block = panel("Transaction detail");
    f.render_widget(
        Paragraph::new(lines).block(block).wrap(Wrap { trim: true }),
        area,
    );
}

fn detail_row<'a>(label: &str, value: impl Into<String>) -> Line<'a> {
    Line::from(vec![
        Span::styled(format!("{label:<16}"), Style::default().fg(DIM)),
        Span::styled(value.into(), Style::default().fg(Color::White)),
    ])
}

fn draw_settings(f: &mut Frame, app: &App, area: Rect) {
    let block = panel("Settings");
    let inner = block.inner(area);
    f.render_widget(block, area);

    let items = [
        ("Lightwalletd endpoint", app.wallet.lightwalletd_url.clone()),
        ("Network", app.wallet.network.clone()),
        ("Lock wallet now", String::new()),
        ("Delete wallet / reset", String::new()),
    ];

    let mut lines: Vec<Line> = Vec::new();
    for (i, (label, value)) in items.iter().enumerate() {
        let selected = i == app.settings_selected;
        let marker = if selected { "› " } else { "  " };
        let label_style = if selected {
            Style::default().fg(ACCENT).add_modifier(Modifier::BOLD)
        } else {
            Style::default().fg(Color::White)
        };
        let mut spans = vec![
            Span::styled(marker, Style::default().fg(ACCENT)),
            Span::styled(*label, label_style),
        ];
        if !value.is_empty() {
            spans.push(Span::styled(
                format!("  ({value})"),
                Style::default().fg(DIM),
            ));
        }
        lines.push(Line::from(spans));
        lines.push(Line::from(""));
    }
    lines.push(Line::from(vec![
        Span::styled("[↑↓] ", Style::default().fg(ACCENT)),
        Span::styled("move    ", Style::default().fg(DIM)),
        Span::styled("[enter] ", Style::default().fg(ACCENT)),
        Span::styled("select", Style::default().fg(DIM)),
    ]));
    f.render_widget(Paragraph::new(lines), inner);
}

fn draw_nav(f: &mut Frame, app: &App, area: Rect) {
    let block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(PANEL_BORDER));
    let inner = block.inner(area);
    f.render_widget(block, area);

    let mut spans: Vec<Span> = Vec::new();
    for (i, tab) in NAV_TABS.iter().enumerate() {
        let active = *tab == app.screen;
        let style = if active {
            Style::default()
                .fg(Color::Black)
                .bg(ACCENT)
                .add_modifier(Modifier::BOLD)
        } else {
            Style::default().fg(DIM)
        };
        spans.push(Span::styled(format!(" {} ", tab.title()), style));
        if i != NAV_TABS.len() - 1 {
            spans.push(Span::raw("  "));
        }
    }
    f.render_widget(
        Paragraph::new(Line::from(spans)).alignment(Alignment::Center),
        inner,
    );
}

fn draw_status(f: &mut Frame, app: &App, area: Rect) {
    let hint = "[q] quit   [1-5] tabs   [l] lock";
    let left = app.status.clone().unwrap_or_default();
    let cols = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Min(0),
            Constraint::Length(hint.len() as u16 + 2),
        ])
        .split(area);
    f.render_widget(
        Paragraph::new(Span::styled(left, Style::default().fg(GREEN))),
        cols[0],
    );
    f.render_widget(
        Paragraph::new(Span::styled(hint, Style::default().fg(DIM))).alignment(Alignment::Right),
        cols[1],
    );
}

fn draw_onboarding(f: &mut Frame, app: &App, area: Rect) {
    let ob = &app.onboarding;
    // A centered card the whole flow lives inside, for a calm first-run feel.
    let card = centered_rect(72, 78, area);

    let (title, body): (&str, Vec<Line>) = match ob.stage {
        Stage::Welcome => ("Welcome to Vizor", welcome_body(ob)),
        Stage::CreateSetPassword => ("Create wallet  ·  Set password", password_body(ob, true)),
        Stage::CreateShowSeed => ("Create wallet  ·  Recovery phrase", seed_body(ob)),
        Stage::CreateDone => ("Create wallet  ·  Ready", create_done_body()),
        Stage::ImportSetPassword => ("Import wallet  ·  Set password", password_body(ob, false)),
        Stage::ImportEnterSeed => ("Import wallet  ·  Recovery phrase", import_seed_body(ob)),
        Stage::ImportBirthday => ("Import wallet  ·  Wallet birthday", birthday_body(ob)),
        Stage::NetworkSelect => ("Network", network_body(ob)),
    };

    let block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(ACCENT))
        .title(Span::styled(
            format!(" {title} "),
            Style::default().fg(ACCENT).add_modifier(Modifier::BOLD),
        ))
        .padding(Padding::new(2, 2, 1, 1));
    f.render_widget(
        Paragraph::new(body).block(block).wrap(Wrap { trim: false }),
        card,
    );
}

fn brand_header() -> Vec<Line<'static>> {
    vec![
        Line::from(vec![
            Span::styled(
                "VIZOR",
                Style::default().fg(ACCENT).add_modifier(Modifier::BOLD),
            ),
            Span::styled("  a terminal Zcash wallet", Style::default().fg(DIM)),
        ]),
        Line::from(""),
    ]
}

fn menu_line<'a>(selected: bool, label: impl Into<String>, hint: &'a str) -> Line<'a> {
    let marker = if selected { "› " } else { "  " };
    let style = if selected {
        Style::default().fg(ACCENT).add_modifier(Modifier::BOLD)
    } else {
        Style::default().fg(Color::White)
    };
    let mut spans = vec![
        Span::styled(marker, Style::default().fg(ACCENT)),
        Span::styled(label.into(), style),
    ];
    if !hint.is_empty() {
        spans.push(Span::styled(format!("   {hint}"), Style::default().fg(DIM)));
    }
    Line::from(spans)
}

fn welcome_body(ob: &Onboarding) -> Vec<Line<'static>> {
    let mut lines = brand_header();
    lines.push(Line::from(Span::styled(
        "No wallet found on this machine. What would you like to do?",
        Style::default().fg(Color::White),
    )));
    lines.push(Line::from(""));
    let hints = [
        "generate a new 24-word wallet",
        "restore from a recovery phrase",
        "choose mainnet, testnet, or a custom profile",
        "exit",
    ];
    for (i, label) in WELCOME_ITEMS.iter().enumerate() {
        lines.push(menu_line(i == ob.welcome_selected, *label, hints[i]));
        lines.push(Line::from(""));
    }
    lines.push(footer("[↑↓] move    [enter] select    [q] quit"));
    lines
}

fn password_body(ob: &Onboarding, create: bool) -> Vec<Line<'static>> {
    let mut lines = Vec::new();
    let intro = if create {
        "Set a password to encrypt this wallet on disk. Vizor locks and unlocks in-app; there is no system keyring involved."
    } else {
        "Set a password to encrypt the imported wallet on disk. It is stored only on this machine, encrypted."
    };
    lines.push(Line::from(Span::styled(intro, Style::default().fg(DIM))));
    lines.push(Line::from(""));

    let pw_active = ob.password_field == PasswordField::Password;
    let cf_active = ob.password_field == PasswordField::Confirm;
    lines.extend(inline_field("Password", &mask(&ob.password), pw_active));
    lines.push(Line::from(""));
    lines.extend(inline_field(
        "Confirm password",
        &mask(&ob.confirm),
        cf_active,
    ));
    lines.push(Line::from(""));

    if let Some(err) = &ob.password_error {
        lines.push(Line::from(Span::styled(
            err.clone(),
            Style::default().fg(RED),
        )));
    } else {
        lines.push(Line::from(Span::styled(
            format!(
                "At least {} characters, English letters/numbers/symbols.",
                Onboarding::MIN_PASSWORD_LEN
            ),
            Style::default().fg(DIM),
        )));
    }
    lines.push(Line::from(""));
    lines.push(footer(
        "[tab] switch field    [enter] continue    [esc] back",
    ));
    lines
}

fn seed_body(ob: &Onboarding) -> Vec<Line<'static>> {
    let words = demo_mnemonic_words();
    let mut lines = Vec::new();
    lines.push(Line::from(Span::styled(
        "Write these 24 words down and store them safely. Anyone with this phrase controls your funds.",
        Style::default().fg(Color::White),
    )));
    lines.push(Line::from(""));

    if !ob.seed_revealed {
        lines.push(Line::from(Span::styled(
            "  •••  phrase hidden  •••",
            Style::default().fg(DIM),
        )));
        lines.push(Line::from(""));
        lines.push(Line::from(Span::styled(
            "Press [r] to reveal when nobody is looking over your shoulder.",
            Style::default().fg(DIM),
        )));
    } else {
        // Three columns of eight numbered words.
        let rows = 8;
        for r in 0..rows {
            let mut spans = Vec::new();
            for c in 0..3 {
                let idx = c * rows + r;
                if idx < words.len() {
                    spans.push(Span::styled(
                        format!("{:>2}. ", idx + 1),
                        Style::default().fg(DIM),
                    ));
                    spans.push(Span::styled(
                        format!("{:<12}", words[idx]),
                        Style::default().fg(Color::White),
                    ));
                }
            }
            lines.push(Line::from(spans));
        }
    }
    lines.push(Line::from(""));

    let ack = if ob.seed_acknowledged { "[x]" } else { "[ ]" };
    let ack_style = if ob.seed_acknowledged {
        Style::default().fg(GREEN)
    } else {
        Style::default().fg(DIM)
    };
    lines.push(Line::from(vec![
        Span::styled(format!("{ack} "), ack_style),
        Span::styled(
            "I have saved my recovery phrase",
            Style::default().fg(Color::White),
        ),
    ]));
    lines.push(Line::from(""));

    let reveal_label = if ob.seed_revealed {
        "[r] hide"
    } else {
        "[r] reveal"
    };
    lines.push(footer(&format!(
        "{reveal_label}    [c] copy to clipboard    [space] acknowledge    [enter] continue"
    )));
    lines
}

fn create_done_body() -> Vec<Line<'static>> {
    vec![
        Line::from(Span::styled(
            "✓ Wallet created",
            Style::default().fg(GREEN).add_modifier(Modifier::BOLD),
        )),
        Line::from(""),
        Line::from(Span::styled(
            "Your wallet is encrypted on this machine and ready to sync from the current chain tip.",
            Style::default().fg(Color::White),
        )),
        Line::from(""),
        footer("[enter] go to wallet"),
    ]
}

fn import_seed_body(ob: &Onboarding) -> Vec<Line<'static>> {
    let count = word_count(&ob.import_seed);
    let valid = is_valid_word_count(&ob.import_seed);
    let mut lines = Vec::new();
    lines.push(Line::from(Span::styled(
        "Enter your recovery phrase, words separated by spaces. 12, 15, 18, 21, or 24 words are accepted.",
        Style::default().fg(DIM),
    )));
    lines.push(Line::from(""));

    // The seed input box (wraps).
    let shown = if ob.import_seed.is_empty() {
        Span::styled("type your phrase…", Style::default().fg(DIM))
    } else {
        Span::styled(ob.import_seed.clone(), Style::default().fg(Color::White))
    };
    lines.push(Line::from(vec![
        Span::styled("› ", Style::default().fg(ACCENT)),
        shown,
        Span::styled("▏", Style::default().fg(ACCENT)),
    ]));
    lines.push(Line::from(""));

    let (marker, color, label) = if count == 0 {
        ("•", DIM, "0 words".to_string())
    } else if valid {
        ("✓", GREEN, format!("{count} words"))
    } else {
        ("✗", RED, format!("{count} words (need 12/15/18/21/24)"))
    };
    lines.push(Line::from(vec![
        Span::styled(format!("{marker} "), Style::default().fg(color)),
        Span::styled(label, Style::default().fg(color)),
    ]));
    lines.push(Line::from(""));
    lines.push(footer("[enter] continue    [esc] back"));
    lines
}

fn birthday_body(ob: &Onboarding) -> Vec<Line<'static>> {
    let mut lines = Vec::new();
    lines.push(Line::from(Span::styled(
        "The wallet birthday is the block height to start scanning from. An accurate height means a faster first sync.",
        Style::default().fg(DIM),
    )));
    lines.push(Line::from(""));

    let opts = [
        (
            BirthdayMode::CurrentTip,
            "Use current chain tip",
            "fastest; for brand-new funds",
        ),
        (
            BirthdayMode::Custom,
            "Enter a specific height",
            "if you know when the wallet was first used",
        ),
        (
            BirthdayMode::Unknown,
            "Unknown",
            "scan from Sapling activation (slowest, safe)",
        ),
    ];
    for (mode, label, hint) in opts {
        let selected = ob.birthday_mode == mode;
        let bullet = if selected { "(•)" } else { "( )" };
        let style = if selected {
            Style::default().fg(ACCENT).add_modifier(Modifier::BOLD)
        } else {
            Style::default().fg(Color::White)
        };
        lines.push(Line::from(vec![
            Span::styled(format!("{bullet} "), Style::default().fg(ACCENT)),
            Span::styled(label, style),
            Span::styled(format!("   {hint}"), Style::default().fg(DIM)),
        ]));
        if mode == BirthdayMode::Custom && selected {
            let val = if ob.birthday_input.is_empty() {
                Span::styled("type a height…", Style::default().fg(DIM))
            } else {
                Span::styled(ob.birthday_input.clone(), Style::default().fg(Color::White))
            };
            lines.push(Line::from(vec![
                Span::styled("      height: ", Style::default().fg(DIM)),
                val,
                Span::styled("▏", Style::default().fg(ACCENT)),
            ]));
        }
        lines.push(Line::from(""));
    }
    lines.push(footer("[↑↓] choose    [enter] finish import    [esc] back"));
    lines
}

fn network_body(ob: &Onboarding) -> Vec<Line<'static>> {
    let profiles = demo_network_profiles();
    let mut lines = Vec::new();
    lines.push(Line::from(Span::styled(
        "Select the network profile for this wallet. Custom profiles come from your config file.",
        Style::default().fg(DIM),
    )));
    lines.push(Line::from(""));

    for (i, p) in profiles.iter().enumerate() {
        let selected = i == ob.network_selected;
        let marker = if selected { "› " } else { "  " };
        let name_style = if selected {
            Style::default().fg(ACCENT).add_modifier(Modifier::BOLD)
        } else {
            Style::default().fg(Color::White)
        };
        let tag = if p.builtin { "built-in" } else { "custom" };
        lines.push(Line::from(vec![
            Span::styled(marker, Style::default().fg(ACCENT)),
            Span::styled(format!("{:<16}", p.name), name_style),
            Span::styled(format!("{:<9}", p.consensus), Style::default().fg(DIM)),
            Span::styled(format!("{tag}"), Style::default().fg(DIM)),
        ]));
        lines.push(Line::from(vec![
            Span::styled("    ", Style::default()),
            Span::styled(p.lightwalletd_url.clone(), Style::default().fg(DIM)),
        ]));
        lines.push(Line::from(""));
    }
    lines.push(footer("[↑↓] move    [enter] select    [esc] back"));
    lines
}

/// A labeled input rendered as owned text lines (so it can sit inside a
/// Paragraph-based card without lifetime headaches).
fn inline_field<'a>(label: &str, value: &str, active: bool) -> Vec<Line<'a>> {
    let label_style = if active {
        Style::default().fg(ACCENT).add_modifier(Modifier::BOLD)
    } else {
        Style::default().fg(DIM)
    };
    let caret = if active { "▏" } else { "" };
    vec![
        Line::from(Span::styled(label.to_string(), label_style)),
        Line::from(vec![
            Span::styled("  ", Style::default()),
            Span::styled(value.to_string(), Style::default().fg(Color::White)),
            Span::styled(caret, Style::default().fg(ACCENT)),
        ]),
    ]
}

fn mask(s: &str) -> String {
    "*".repeat(s.chars().count())
}

fn footer<'a>(hint: &str) -> Line<'a> {
    Line::from(Span::styled(hint.to_string(), Style::default().fg(DIM)))
}

fn draw_unlock(f: &mut Frame, app: &App, area: Rect) {
    let box_area = centered_rect(50, 40, area);

    let mut lines = vec![
        Line::from(Span::styled(
            "VIZOR",
            Style::default().fg(ACCENT).add_modifier(Modifier::BOLD),
        )),
        Line::from(Span::styled("Zcash wallet", Style::default().fg(DIM))),
        Line::from(""),
        Line::from(Span::styled(
            "Enter password to unlock",
            Style::default().fg(Color::White),
        )),
        Line::from(""),
        Line::from(vec![
            Span::styled("  ", Style::default()),
            Span::styled(
                "*".repeat(app.password_input.len()),
                Style::default().fg(Color::White),
            ),
            Span::styled("▏", Style::default().fg(ACCENT)),
        ]),
    ];
    if app.unlock_error {
        lines.push(Line::from(""));
        lines.push(Line::from(Span::styled(
            "Incorrect password",
            Style::default().fg(RED),
        )));
    }
    lines.push(Line::from(""));
    lines.push(Line::from(Span::styled(
        "[enter] unlock    [esc] quit",
        Style::default().fg(DIM),
    )));

    let block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(ACCENT))
        .padding(Padding::new(2, 2, 1, 1));
    f.render_widget(
        Paragraph::new(lines)
            .block(block)
            .alignment(Alignment::Center),
        box_area,
    );
}

fn centered_rect(percent_x: u16, percent_y: u16, area: Rect) -> Rect {
    let vert = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage((100 - percent_y) / 2),
            Constraint::Percentage(percent_y),
            Constraint::Percentage((100 - percent_y) / 2),
        ])
        .split(area);
    Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage((100 - percent_x) / 2),
            Constraint::Percentage(percent_x),
            Constraint::Percentage((100 - percent_x) / 2),
        ])
        .split(vert[1])[1]
}

fn parse_amount(s: &str) -> u64 {
    // Skeleton only: rough ZEC string -> zatoshi for the confirmation preview.
    let v: f64 = s.parse().unwrap_or(0.0);
    (v * 100_000_000.0) as u64
}
