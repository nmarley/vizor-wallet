//! App state machine and screen router for the skeleton spike.

use crate::mock::Wallet;
use crate::onboarding::Onboarding;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Screen {
    /// First-run onboarding (create / import / network). Sub-state lives in
    /// `App::onboarding`.
    Onboarding,
    Unlock,
    Home,
    Receive,
    Send,
    Transactions,
    Settings,
}

impl Screen {
    pub fn title(self) -> &'static str {
        match self {
            Screen::Onboarding => "Welcome",
            Screen::Unlock => "Unlock",
            Screen::Home => "Home",
            Screen::Receive => "Receive",
            Screen::Send => "Send",
            Screen::Transactions => "Transactions",
            Screen::Settings => "Settings",
        }
    }
}

/// The tabs reachable from the bottom nav once unlocked, in order.
pub const NAV_TABS: [Screen; 5] = [
    Screen::Home,
    Screen::Receive,
    Screen::Send,
    Screen::Transactions,
    Screen::Settings,
];

/// Which address the Receive screen is showing.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ReceiveKind {
    Unified,
    Transparent,
}

/// Send-flow sub-state so we can preview the confirm step.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SendStage {
    Editing,
    Confirming,
    Sent,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SendField {
    Address,
    Amount,
}

pub struct App {
    pub screen: Screen,
    pub wallet: Wallet,
    pub should_quit: bool,

    // First-run onboarding sub-state (only meaningful on Screen::Onboarding).
    pub onboarding: Onboarding,

    // Unlock screen
    pub password_input: String,
    pub unlock_error: bool,

    // Receive screen
    pub receive_kind: ReceiveKind,

    // Transactions screen
    pub tx_selected: usize,
    pub tx_detail_open: bool,

    // Send screen
    pub send_stage: SendStage,
    pub send_field: SendField,
    pub send_address: String,
    pub send_amount: String,

    // Settings screen
    pub settings_selected: usize,

    // Transient status line message
    pub status: Option<String>,
}

impl App {
    pub fn new() -> Self {
        App {
            screen: Screen::Unlock,
            wallet: Wallet::demo(),
            should_quit: false,
            onboarding: Onboarding::new(),
            password_input: String::new(),
            unlock_error: false,
            receive_kind: ReceiveKind::Unified,
            tx_selected: 0,
            tx_detail_open: false,
            send_stage: SendStage::Editing,
            send_field: SendField::Address,
            send_address: String::new(),
            send_amount: String::new(),
            settings_selected: 0,
            status: None,
        }
    }

    /// First-run entry: no wallet file exists yet, so start at onboarding.
    pub fn new_first_run() -> Self {
        let mut app = App::new();
        app.screen = Screen::Onboarding;
        app
    }

    /// Finish onboarding (mock create/import succeeded): drop into Home with a
    /// fresh sync, mirroring the real post-create flow.
    pub fn finish_onboarding(&mut self, welcome_msg: &str) {
        self.onboarding.reset_flow_state();
        self.goto(Screen::Home);
        self.status = Some(welcome_msg.to_string());
    }

    pub fn goto(&mut self, screen: Screen) {
        self.screen = screen;
        self.status = None;
    }

    /// Mock unlock: any non-empty password works, "wrong" fails, to demo the
    /// error state without real crypto.
    pub fn try_unlock(&mut self) {
        if self.password_input.is_empty() || self.password_input == "wrong" {
            self.unlock_error = true;
            self.password_input.clear();
            return;
        }
        self.unlock_error = false;
        self.password_input.clear();
        self.goto(Screen::Home);
        self.status = Some("Wallet unlocked".to_string());
    }

    pub fn lock(&mut self) {
        self.password_input.clear();
        self.unlock_error = false;
        self.goto(Screen::Unlock);
    }
}
