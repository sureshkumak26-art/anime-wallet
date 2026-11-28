use super::with_utm_source;
use primitives::{GEM_ANDROID_PACKAGE_ID, GEM_API_HOST, Platform, PlatformStore};

#[derive(uniffi::Enum, Clone)]
pub enum PublicUrl {
    Website,
    Assets,
    PrivacyPolicy,
    TermsOfService,
    Support,
    CodebaseIos,
    CodebaseAndroid,
    AppStore,
    PlayStore,
    APK,
    DMG,
}

pub const WEBSITE_URL: &str = "https://github.com/sureshkumak26-art/anime-wallet";
pub const ASSETS_URL: &str = "https://assets.gemwallet.com";
pub const DOWNLOADS_URL: &str = "https://github.com/sureshkumak26-art/anime-wallet/releases";
pub const API_URL: &str = "https://api.gemwallet.com";
pub const DEVICE_STREAM_PATH: &str = "/v1/devices/stream";

pub fn apk_download_url(version: &str) -> String {
    format!("{DOWNLOADS_URL}/tag/v{version}")
}

pub fn dmg_download_url(version: &str) -> String {
    format!("{DOWNLOADS_URL}/tag/v{version}")
}

pub fn device_stream_url() -> String {
    format!("wss://{GEM_API_HOST}{DEVICE_STREAM_PATH}")
}

#[uniffi::export]
impl PublicUrl {
    pub fn url_for(&self, platform: Platform) -> String {
        with_utm_source(&self.url(), platform)
    }
}

impl PublicUrl {
    pub fn url(&self) -> String {
        match self {
            Self::Website => WEBSITE_URL.to_string(),
            Self::Assets => ASSETS_URL.to_string(),
            Self::PrivacyPolicy => format!("{WEBSITE_URL}/privacy"),
            Self::TermsOfService => format!("{WEBSITE_URL}/terms"),
            Self::Support => "https://github.com/sureshkumak26-art/anime-wallet/issues".to_string(),
            Self::CodebaseIos => "https://github.com/sureshkumak26-art/anime-wallet".to_string(),
            Self::CodebaseAndroid => "https://github.com/sureshkumak26-art/anime-wallet".to_string(),
            Self::AppStore => "https://github.com/sureshkumak26-art/anime-wallet/releases/latest".to_string(),
            Self::PlayStore => "https://github.com/sureshkumak26-art/anime-wallet/releases/latest".to_string(),
            Self::APK => format!("{DOWNLOADS_URL}/latest"),
            Self::DMG => format!("{DOWNLOADS_URL}/latest"),
        }
    }

    pub fn for_store(store: PlatformStore) -> Self {
        match store {
            PlatformStore::AppStore => Self::AppStore,
            PlatformStore::GooglePlay => Self::PlayStore,
            PlatformStore::Fdroid | PlatformStore::Huawei | PlatformStore::SolanaStore | PlatformStore::SamsungStore | PlatformStore::ApkUniversal | PlatformStore::Emerald | PlatformStore::Local => Self::APK,
            PlatformStore::MacDmg => Self::DMG,
        }
    }
}
