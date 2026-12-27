use semver::Version;
use serde::Deserialize;
use std::time::Duration;

pub const REPO: &str = env!("CARGO_PKG_REPOSITORY");
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Deserialize)]
struct Release {
    tag_name: String,
    draft: bool,
    prerelease: bool,
    assets: Vec<Asset>,
}

#[derive(Deserialize)]
struct Asset {
    name: String,
    size: u64,
    digest: Option<String>,
}

#[derive(Clone, Debug)]
pub struct Package {
    pub tag: String,
    pub name: String,
    pub size: u64,
    pub hash: String,
}

pub fn request(url: &str, timeout: u64) -> Result<ureq::Body, String> {
    let agent = ureq::Agent::config_builder()
        .https_only(true)
        .timeout_global(Some(Duration::from_secs(timeout)))
        .user_agent(concat!("RAVE-MP/", env!("CARGO_PKG_VERSION")))
        .build()
        .new_agent();
    let response = agent.get(url).call().map_err(|e| match e {
        ureq::Error::StatusCode(404) => {
            "Release unavailable. Check that the repository and release are public."
        }
        ureq::Error::StatusCode(403 | 429) => "GitHub limited the request. Try again later.",
        _ => "Could not reach GitHub. Check your connection and try again.",
    })?;
    if !response.status().is_success() {
        return Err("GitHub did not return the requested file.".into());
    }
    Ok(response.into_body())
}

pub fn check(previews: bool, portable: bool) -> Result<Option<Package>, String> {
    let repo = REPO
        .strip_prefix("https://github.com/")
        .ok_or("Invalid repository.")?;
    let url = format!("https://api.github.com/repos/{repo}/releases?per_page=100");
    let data = request(&url, 15)?
        .with_config()
        .limit(8 * 1024 * 1024)
        .read_to_vec()
        .map_err(|_| "Unable to read the release list.")?;
    select(&data, previews, portable)
}

fn select(data: &[u8], previews: bool, portable: bool) -> Result<Option<Package>, String> {
    let list: Vec<Release> = serde_json::from_slice(data).map_err(|_| "Invalid release list.")?;
    if list.is_empty() {
        return Err("No published releases yet. This build remains available locally.".into());
    }
    let current = Version::parse(VERSION).map_err(|_| "Invalid installed version.")?;
    let newest = list
        .into_iter()
        .filter_map(|release| {
            let version = Version::parse(release.tag_name.strip_prefix('v')?).ok()?;
            if release.draft
                || !version.build.is_empty()
                || (!previews && (release.prerelease || !version.pre.is_empty()))
                || version <= current
            {
                return None;
            }
            Some((version, release))
        })
        .max_by(|a, b| a.0.cmp(&b.0));
    let Some((version, release)) = newest else {
        return Ok(None);
    };
    let suffix = if portable {
        "win64-portable.zip"
    } else {
        "win64.msi"
    };
    let name = format!("RAVE-MP-{version}-{suffix}");
    let asset = release
        .assets
        .into_iter()
        .find(|a| a.name == name && (1..=512 * 1024 * 1024).contains(&a.size))
        .ok_or_else(|| format!("v{version} has no compatible Windows package."))?;
    let hash = asset
        .digest
        .as_deref()
        .and_then(|d| d.strip_prefix("sha256:"))
        .filter(|s| s.len() == 64 && s.bytes().all(|b| b.is_ascii_hexdigit()))
        .ok_or("Missing GitHub SHA-256 digest. Download blocked.")?;
    Ok(Some(Package {
        tag: release.tag_name,
        name,
        size: asset.size,
        hash: hash.to_ascii_lowercase(),
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    fn release(v: &str, preview: bool) -> serde_json::Value {
        let assets=["win64.msi","win64-portable.zip"].map(|suffix| json!({
            "name":format!("RAVE-MP-{v}-{suffix}"), "size":111,"digest":format!("sha256:{}","ab".repeat(32))
        }));
        json!({"tag_name":format!("v{v}"),"draft":false,"prerelease":preview,"assets":assets})
    }
    #[test]
    fn respects_channel_version_and_layout() {
        let mut draft = release("99.0.0", false);
        draft["draft"] = json!(true);
        let cases = json!([
            release("3.0.0-beta.1", false),
            draft,
            release("2.1.0", true),
            release("1.11.0", false),
            release("1.9.0", false)
        ])
        .to_string();
        let stable = select(cases.as_bytes(), false, false).unwrap().unwrap();
        assert_eq!(stable.name, "RAVE-MP-1.11.0-win64.msi");
        let beta = select(cases.as_bytes(), true, true).unwrap().unwrap();
        assert_eq!(beta.name, "RAVE-MP-3.0.0-beta.1-win64-portable.zip");
        let same = json!([release(VERSION, false), release("0.0.1", false)]).to_string();
        assert!(select(same.as_bytes(), true, true).unwrap().is_none());
    }
    #[test]
    fn refuses_missing_digest_or_incorrect_package() {
        let mut entry = release("42.0.0", false);
        entry["assets"][0]["digest"] = json!(null);
        entry["assets"][1]["name"] = json!("wrong.zip");
        let s = json!([entry]).to_string();
        for portable in [false, true] {
            assert!(select(s.as_bytes(), false, portable).is_err());
        }
        assert!(select(b"[]", false, false).is_err());
        assert!(select(b"not json", false, false).is_err());
    }
}
