//! Mock wallet data for the skeleton spike. None of this is real; it exists
//! only so we can evaluate the TUI look-and-feel before wiring wallet-core.

#[derive(Clone)]
pub struct Account {
    // Shown once multi-account lands; kept so mock data mirrors the real model.
    #[allow(dead_code)]
    pub name: String,
    pub unified_address: String,
    pub transparent_address: String,
    pub shielded_zatoshi: u64,
    pub transparent_zatoshi: u64,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum TxDirection {
    Received,
    Sent,
}

#[derive(Clone)]
pub struct Tx {
    pub direction: TxDirection,
    pub zatoshi: u64,
    pub confirmations: u32,
    pub timestamp: String,
    pub txid: String,
    pub memo: Option<String>,
    pub counterparty: String,
}

#[derive(Clone)]
pub struct SyncState {
    pub scanned_height: u64,
    pub chain_tip: u64,
    pub percent: f64,
    pub syncing: bool,
}

/// A named network profile. Consensus type is one of the three the Zcash
/// protocol supports (main/test/regtest); a profile layers a lightwalletd
/// endpoint and optional birthday on top, so devs can define many profiles.
///
/// Kept for the forthcoming Settings network picker (config-file driven), not
/// used during onboarding — network selection is a Settings concern, not a
/// first-run one.
#[allow(dead_code)]
#[derive(Clone)]
pub struct NetworkProfile {
    pub name: String,
    pub consensus: String, // "main" | "test" | "regtest"
    pub lightwalletd_url: String,
    pub builtin: bool,
}

#[allow(dead_code)]
pub fn demo_network_profiles() -> Vec<NetworkProfile> {
    vec![
        NetworkProfile {
            name: "Mainnet".to_string(),
            consensus: "main".to_string(),
            lightwalletd_url: "https://zec.rocks:443".to_string(),
            builtin: true,
        },
        NetworkProfile {
            name: "Testnet".to_string(),
            consensus: "test".to_string(),
            lightwalletd_url: "https://testnet.zec.rocks:443".to_string(),
            builtin: true,
        },
        NetworkProfile {
            name: "local-regtest".to_string(),
            consensus: "regtest".to_string(),
            lightwalletd_url: "http://127.0.0.1:9067".to_string(),
            builtin: false,
        },
    ]
}

/// A demo 24-word mnemonic (BIP39 test vector). Not a real wallet.
pub const DEMO_MNEMONIC: &str = "abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon art";

pub fn demo_mnemonic_words() -> Vec<&'static str> {
    DEMO_MNEMONIC.split_whitespace().collect()
}

pub struct Wallet {
    pub account: Account,
    pub txs: Vec<Tx>,
    pub sync: SyncState,
    pub lightwalletd_url: String,
    pub network: String,
}

impl Wallet {
    pub fn demo() -> Self {
        let account = Account {
            name: "Main account".to_string(),
            unified_address:
                "u1l8xunezsvhq8fgzfl7404m450nwnd76zshscn6nfys7vyz2ywyh4cc5daaq0c7q2su5lqfh23sp7fkf3kt27ve5948mzpfdvckzaect2jtte308mkwlycj2u0eac07f5hg"
                    .to_string(),
            transparent_address: "t1KsSypm5xR7pV8P8AbY6dF3nHqZ9wJmXpQ".to_string(),
            shielded_zatoshi: 342_500_000,
            transparent_zatoshi: 12_000_000,
        };

        let txs = vec![
            Tx {
                direction: TxDirection::Received,
                zatoshi: 150_000_000,
                confirmations: 1204,
                timestamp: "2026-07-01 14:22".to_string(),
                txid: "9f2a1c7b8e3d4f5061728394a5b6c7d8e9f0a1b2c3d4e5f60718293a4b5c6d7e"
                    .to_string(),
                memo: Some("thanks for lunch".to_string()),
                counterparty: "u1recipient...9xk2".to_string(),
            },
            Tx {
                direction: TxDirection::Sent,
                zatoshi: 25_000_000,
                confirmations: 842,
                timestamp: "2026-06-28 09:11".to_string(),
                txid: "1a2b3c4d5e6f708192a3b4c5d6e7f8091a2b3c4d5e6f708192a3b4c5d6e7f809"
                    .to_string(),
                memo: None,
                counterparty: "t1ExternalAddr...4mQ".to_string(),
            },
            Tx {
                direction: TxDirection::Received,
                zatoshi: 200_000_000,
                confirmations: 2100,
                timestamp: "2026-06-20 18:47".to_string(),
                txid: "abcdef0123456789abcdef0123456789abcdef0123456789abcdef0123456789"
                    .to_string(),
                memo: Some("payment for invoice #42".to_string()),
                counterparty: "u1sender...7bn3".to_string(),
            },
            Tx {
                direction: TxDirection::Sent,
                zatoshi: 7_500_000,
                confirmations: 5,
                timestamp: "2026-07-03 08:02".to_string(),
                txid: "fedcba9876543210fedcba9876543210fedcba9876543210fedcba9876543210"
                    .to_string(),
                memo: Some("coffee".to_string()),
                counterparty: "u1friend...2kd9".to_string(),
            },
        ];

        let sync = SyncState {
            scanned_height: 2_685_432,
            chain_tip: 2_685_500,
            percent: 0.94,
            syncing: true,
        };

        Wallet {
            account,
            txs,
            sync,
            lightwalletd_url: "https://zec.rocks:443".to_string(),
            network: "mainnet".to_string(),
        }
    }
}

/// Format zatoshi as a ZEC string, e.g. 342_500_000 -> "3.425 ZEC".
pub fn format_zec(zatoshi: u64) -> String {
    let zec = zatoshi / 100_000_000;
    let frac = zatoshi % 100_000_000;
    let frac_str = format!("{frac:08}");
    let trimmed = frac_str.trim_end_matches('0');
    if trimmed.is_empty() {
        format!("{zec} ZEC")
    } else {
        format!("{zec}.{trimmed} ZEC")
    }
}
