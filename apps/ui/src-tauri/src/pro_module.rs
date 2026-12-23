use base64::{engine::general_purpose::STANDARD, Engine as _};

const PAGES: &str = "https://oneiros90.github.io/fidorust/";

/// Download the Pro module, in base64. The interface may not fetch from other sites.
#[tauri::command]
pub async fn fetch_pro_module(url: String) -> Result<String, String> {
    if !is_allowed(&url, cfg!(debug_assertions)) {
        return Err("blocked module url".into());
    }
    download(&url).await.map_err(|err| err.to_string())
}

async fn download(url: &str) -> reqwest::Result<String> {
    let response = reqwest::get(url).await?.error_for_status()?;
    Ok(STANDARD.encode(response.bytes().await?))
}

/// While developing, the module can also come from this computer.
fn is_allowed(url: &str, developing: bool) -> bool {
    let local = ["http://127.0.0.1:", "http://localhost:"];
    url.starts_with(PAGES)
        || developing
            && local.iter().any(|host| url.starts_with(host))
            && url.contains("/pro/")
            && url.ends_with("/fidorust-pro.dat")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn where_the_module_may_come_from() {
        let pages = "https://oneiros90.github.io/fidorust/pro/1.0.0/fidorust-pro.dat";
        let local = "http://127.0.0.1:4173/pro/1.0.0/fidorust-pro.dat";
        assert!(is_allowed(pages, false));
        assert!(is_allowed(local, true));
        assert!(!is_allowed(local, false));
        for url in [
            "https://oneiros90.github.io/other/pro/1.0.0/fidorust-pro.dat",
            "https://oneiros90.github.io.example.com/fidorust/",
            "http://127.0.0.1:4173/secret",
            "http://192.168.0.1:80/pro/1.0.0/fidorust-pro.dat",
        ] {
            assert!(!is_allowed(url, true), "{url}");
        }
    }
}
