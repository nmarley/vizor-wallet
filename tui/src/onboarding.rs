//! Onboarding state machine for the skeleton spike.
//!
//! Covers first-run flows: welcome, create wallet, import wallet, and network
//! profile selection. All state here is mock; no keys, crypto, or network I/O.

/// Where the user is in the first-run experience. `None`-equivalent (an
/// unlocked/existing wallet) is represented by the app not being in an
/// onboarding screen at all.
#[derive(Clone, PartialEq, Eq)]
pub enum Stage {
    /// Landing screen: create / import / network / quit.
    Welcome,

    /// Create path.
    CreateSetPassword,
    CreateShowSeed,
    CreateDone,

    /// Import path.
    ImportSetPassword,
    ImportEnterSeed,
    ImportBirthday,

    /// Network profile picker (reachable from Welcome).
    NetworkSelect,
}

/// Which password field is focused on a set-password screen.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum PasswordField {
    Password,
    Confirm,
}

/// Birthday-height entry mode on the import path.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BirthdayMode {
    /// Use the current chain tip (fastest, default for most users).
    CurrentTip,
    /// User types an explicit height.
    Custom,
    /// Unknown: scan from Sapling activation (slowest, safe fallback).
    Unknown,
}

/// Options the Welcome screen offers, in order.
pub const WELCOME_ITEMS: [&str; 4] = [
    "Create new wallet",
    "Import existing wallet",
    "Network",
    "Quit",
];

pub struct Onboarding {
    pub stage: Stage,

    // Welcome
    pub welcome_selected: usize,

    // Set password (shared by create + import)
    pub password: String,
    pub confirm: String,
    pub password_field: PasswordField,
    pub password_error: Option<String>,

    // Create: show seed
    pub seed_revealed: bool,
    pub seed_acknowledged: bool,

    // Import: enter seed
    pub import_seed: String,

    // Import: birthday
    pub birthday_mode: BirthdayMode,
    pub birthday_input: String,

    // Network select
    pub network_selected: usize,
}

impl Onboarding {
    pub fn new() -> Self {
        Onboarding {
            stage: Stage::Welcome,
            welcome_selected: 0,
            password: String::new(),
            confirm: String::new(),
            password_field: PasswordField::Password,
            password_error: None,
            seed_revealed: false,
            seed_acknowledged: false,
            import_seed: String::new(),
            birthday_mode: BirthdayMode::CurrentTip,
            birthday_input: String::new(),
            network_selected: 0,
        }
    }

    /// Reset transient per-flow state when leaving/re-entering a flow so a
    /// back-and-forth doesn't leak a half-typed password or revealed seed.
    pub fn reset_flow_state(&mut self) {
        self.password.clear();
        self.confirm.clear();
        self.password_field = PasswordField::Password;
        self.password_error = None;
        self.seed_revealed = false;
        self.seed_acknowledged = false;
        self.import_seed.clear();
        self.birthday_mode = BirthdayMode::CurrentTip;
        self.birthday_input.clear();
    }

    /// Minimum password length for the desktop form factor (matches the
    /// desktop app's `kWalletPasswordMinLength`).
    pub const MIN_PASSWORD_LEN: usize = 8;

    /// Validate the set-password fields. Returns an error message to show, or
    /// `None` if the password is acceptable. Mirrors the ASCII-only policy.
    pub fn validate_password(&self) -> Option<String> {
        if self.password.chars().count() < Self::MIN_PASSWORD_LEN {
            return Some(format!(
                "Password must be at least {} characters.",
                Self::MIN_PASSWORD_LEN
            ));
        }
        if !self
            .password
            .chars()
            .all(|c| c.is_ascii() && !c.is_control())
        {
            return Some("Use only English letters, numbers, and symbols.".to_string());
        }
        if self.password != self.confirm {
            return Some("Passwords do not match.".to_string());
        }
        None
    }
}

/// Count the words in a mnemonic entry, tolerating extra whitespace.
pub fn word_count(seed: &str) -> usize {
    seed.split_whitespace().count()
}

/// Accepted BIP39 word counts. Import is liberal (12/15/18/21/24); create
/// always produces 24.
pub const VALID_WORD_COUNTS: [usize; 5] = [12, 15, 18, 21, 24];

pub fn is_valid_word_count(seed: &str) -> bool {
    VALID_WORD_COUNTS.contains(&word_count(seed))
}
