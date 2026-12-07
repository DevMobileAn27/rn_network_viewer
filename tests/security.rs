use rn_network_viewer::{
    rn_server::{DEFAULT_TOKEN, ServerConfig},
    security::{create_token, matches_bearer, private_ipv4_addresses, valid_token},
    settings::AppSettings,
};
use serde_json::json;

#[test]
fn credentials_use_os_randomness_and_exact_bearer_matching() {
    let first = create_token().unwrap();
    let second = create_token().unwrap();
    assert!(valid_token(&first) && valid_token(&second));
    assert_ne!(first, second);
    assert_ne!(first, DEFAULT_TOKEN);
    assert!(matches_bearer(Some(&format!("Bearer {first}")), &first));
    for header in [
        None,
        Some(""),
        Some("Bearer invalid"),
        Some("bearer invalid"),
    ] {
        assert!(!matches_bearer(header, &first));
    }
    assert!(!matches_bearer(Some(&format!("Bearer {second}")), &first));
    for invalid in [
        "".into(),
        "a".repeat(42),
        "a".repeat(44),
        " ".repeat(43),
        "é".repeat(43),
    ] {
        assert!(!valid_token(&invalid));
    }
}

#[test]
fn mcp_token_is_independent_persisted_and_failure_does_not_change_it() {
    let dir = std::env::temp_dir().join(format!("rnv-security-settings-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("settings.json");
    let mut settings = AppSettings::load(&path).unwrap();
    assert!(!settings.mcp_token_ready());
    settings.ensure_mcp_token().unwrap();
    assert!(settings.mcp_token_ready());
    let original = settings.mcp_token().to_owned();
    assert_eq!(AppSettings::load(&path).unwrap().mcp_token(), original);
    let config = ServerConfig {
        token: create_token().unwrap(),
        ..Default::default()
    };
    settings.set_viewer_config(&config).unwrap();
    assert_eq!(settings.mcp_token(), original);
    let next = create_token().unwrap();
    settings.set_mcp_token(&next).unwrap();
    assert_eq!(AppSettings::load(&path).unwrap().mcp_token(), next);
    assert_eq!(settings.viewer_config(), config);
    assert!(settings.set_mcp_token("invalid").is_err());
    assert_eq!(settings.mcp_token(), next);
    std::fs::remove_file(&path).unwrap();
    std::fs::remove_dir(&dir).unwrap();
    assert!(settings.set_mcp_token(&original).is_err());
    assert_eq!(settings.mcp_token(), next);
    let mut invalid = AppSettings::from_preferences(json!({"mcpToken":"bad"}));
    assert!(invalid.ensure_mcp_token().is_err());
    assert!(!invalid.mcp_token_ready());
}

#[test]
fn lan_address_list_contains_only_unique_private_ipv4_addresses() {
    let addresses = private_ipv4_addresses().unwrap();
    assert!(addresses.iter().all(|ip| ip.is_private()));
    assert!(addresses.windows(2).all(|pair| pair[0] < pair[1]));
}

#[test]
fn disabling_lan_preserves_the_preferred_address_for_the_next_launch() {
    let mut settings = AppSettings::default();
    let lan = ServerConfig {
        bind_address: "10.20.30.40".into(),
        lan_cidr: "10.20.30.0/24".into(),
        ..Default::default()
    };
    settings.set_viewer_config(&lan).unwrap();
    settings
        .set_viewer_config(&ServerConfig {
            bind_address: "127.0.0.1".into(),
            ..lan
        })
        .unwrap();
    assert_eq!(settings.preferred_lan_address(), "10.20.30.40");
}
