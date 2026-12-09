// PN Academy Support branding. Applied before any config is read, the same way a
// RustDesk custom client applies its signed custom.txt.
//
// The server values are compiled in from the repository variables
// PN_RENDEZVOUS_SERVER, PN_RELAY_SERVER and PN_RS_PUB_KEY; when they are empty
// PN Academy's own server below is used.

pub const APP_NAME: &str = "PN-Academy-Support";

pub fn apply() {
    use base::config::keys;
    use hbb_common::config;

    *config::APP_NAME.write().unwrap() = APP_NAME.to_owned();

    // Updates come from PN Academy, never from the upstream RustDesk release feed.
    config::OVERWRITE_LOCAL_SETTINGS
        .write()
        .unwrap()
        .insert(keys::OPTION_ENABLE_CHECK_UPDATE.to_owned(), "N".to_owned());

    let mut settings = config::OVERWRITE_SETTINGS.write().unwrap();
    settings.insert(keys::OPTION_ALLOW_AUTO_UPDATE.to_owned(), "N".to_owned());
    let preset = [
        (
            keys::OPTION_CUSTOM_RENDEZVOUS_SERVER,
            option_env!("PN_RENDEZVOUS_SERVER"),
            PN_SERVER,
        ),
        (
            keys::OPTION_RELAY_SERVER,
            option_env!("PN_RELAY_SERVER"),
            PN_SERVER,
        ),
        (keys::OPTION_KEY, option_env!("PN_RS_PUB_KEY"), PN_SERVER_KEY),
    ];
    for (k, v, default) in preset {
        let v = v.map(str::trim).filter(|v| !v.is_empty()).unwrap_or(default);
        settings.insert(k.to_owned(), v.to_owned());
    }
}

// PN Academy's own RustDesk Server OSS (Hetzner, Nuremberg), used when the
// repository variables are empty. Neither value is secret: the key is the public half.
const PN_SERVER: &str = "116.203.116.83";
const PN_SERVER_KEY: &str = "teSQXeaew+A89BEIanI4q9UetII8ncZ+mTorzWJUrRg=";
