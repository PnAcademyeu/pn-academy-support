// PN Academy Support branding. Applied before any config is read, the same way a
// RustDesk custom client applies its signed custom.txt.
//
// The server values are compiled in from the repository variables
// PN_RENDEZVOUS_SERVER, PN_RELAY_SERVER and PN_RS_PUB_KEY; when they are empty the
// stock RustDesk defaults stay in effect.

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
        ),
        (keys::OPTION_RELAY_SERVER, option_env!("PN_RELAY_SERVER")),
        (keys::OPTION_KEY, option_env!("PN_RS_PUB_KEY")),
    ];
    for (k, v) in preset {
        if let Some(v) = v.map(str::trim).filter(|v| !v.is_empty()) {
            settings.insert(k.to_owned(), v.to_owned());
        }
    }
}
