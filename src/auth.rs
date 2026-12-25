use crate::lang::tr;
use crate::tf;
use crate::net::{AGENT, Ctx, Result};
use crate::store::{self, ROOT};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

const CLIENT_ID: &str = "00000000402b5328";
const SCOPE: &str = "service::user.auth.xboxlive.com::MBI_SSL";
const SERVICES: &str = "https://api.minecraftservices.com";

#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Account {
    pub name: String,
    pub uuid: String,
    pub token: String,
    pub expires: u64,
    refresh: String,
}

pub fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

pub fn load() -> Option<Account> {
    let data = std::fs::read(ROOT.join("account.bin")).ok()?;
    serde_json::from_slice(&store::protect(&data, true).ok()?).ok()
}

fn store_account(account: &Account) -> Result<()> {
    let data = serde_json::to_vec(account).ctx(tr("Konto speichern"))?;
    store::write_atomic(&ROOT.join("account.bin"), &store::protect(&data, false)?)
}

pub fn logout() {
    let _ = std::fs::remove_file(ROOT.join("account.bin"));
}

fn form(url: &str, fields: &[(&str, &str)]) -> Result<Value> {
    AGENT
        .post(url)
        .config()
        .http_status_as_error(false)
        .build()
        .send_form(fields.iter().copied())
        .ctx(tr("Microsoft-Anmeldung"))?
        .body_mut()
        .read_json()
        .ctx(tr("Microsoft-Antwort"))
}

fn post(url: &str, body: Value) -> Result<(u16, Value)> {
    let mut res = AGENT
        .post(url)
        .config()
        .http_status_as_error(false)
        .build()
        .header("Accept", "application/json")
        .send_json(&body)
        .ctx(tr("Anmeldung"))?;
    let status = res.status().as_u16();
    Ok((status, res.body_mut().read_json().unwrap_or(Value::Null)))
}

fn field<'a>(value: &'a Value, what: &str) -> Result<&'a str> {
    value.as_str().ok_or_else(|| tf!("Anmeldung: {what} fehlt"; what = what))
}

pub struct DeviceCode {
    pub user_code: String,
    pub url: String,
    device_code: String,
    interval: u64,
    expires: u64,
}

pub fn request_code() -> Result<DeviceCode> {
    let r = form("https://login.live.com/oauth20_connect.srf", &[("client_id", CLIENT_ID), ("response_type", "device_code"), ("scope", SCOPE)])?;
    Ok(DeviceCode {
        user_code: field(&r["user_code"], "Code")?.into(),
        url: field(&r["verification_uri"], "Adresse")?.into(),
        device_code: field(&r["device_code"], "Gerätecode")?.into(),
        interval: r["interval"].as_u64().unwrap_or(5),
        expires: now() + r["expires_in"].as_u64().unwrap_or(900),
    })
}

pub fn wait_for_login(code: &DeviceCode, cancelled: impl Fn() -> bool) -> Result<Account> {
    while now() < code.expires {
        std::thread::sleep(Duration::from_secs(code.interval));
        if cancelled() {
            return Err(tr("Anmeldung abgebrochen").into());
        }
        let r = form(
            "https://login.live.com/oauth20_token.srf",
            &[("client_id", CLIENT_ID), ("grant_type", "urn:ietf:params:oauth:grant-type:device_code"), ("device_code", &code.device_code)],
        )?;
        match r["error"].as_str() {
            None => return finish(&r),
            Some("authorization_pending" | "slow_down") => {}
            Some(e) => return Err(tf!("Anmeldung abgelehnt ({e})"; e = e)),
        }
    }
    Err(tr("Der Code ist abgelaufen").into())
}

pub fn refreshed(account: &Account) -> Result<Account> {
    if account.expires > now() + 300 {
        return Ok(account.clone());
    }
    let r = form(
        "https://login.live.com/oauth20_token.srf",
        &[("client_id", CLIENT_ID), ("grant_type", "refresh_token"), ("refresh_token", &account.refresh), ("scope", SCOPE)],
    )?;
    if r["error"].is_string() {
        return Err(tr("Anmeldung abgelaufen, bitte neu anmelden").into());
    }
    finish(&r)
}

fn finish(oauth: &Value) -> Result<Account> {
    let access = field(&oauth["access_token"], "Token")?;
    let (_, xbl) = post(
        "https://user.auth.xboxlive.com/user/authenticate",
        json!({"Properties": {"AuthMethod": "RPS", "SiteName": "user.auth.xboxlive.com", "RpsTicket": format!("t={access}")}, "RelyingParty": "http://auth.xboxlive.com", "TokenType": "JWT"}),
    )?;
    let (status, xsts) = post(
        "https://xsts.auth.xboxlive.com/xsts/authorize",
        json!({"Properties": {"SandboxId": "RETAIL", "UserTokens": [field(&xbl["Token"], "Xbox-Token")?]}, "RelyingParty": "rp://api.minecraftservices.com/", "TokenType": "JWT"}),
    )?;
    if status == 401 {
        return Err(match xsts["XErr"].as_u64() {
            Some(2148916233) => "Dieses Microsoft-Konto hat noch kein Xbox-Profil".into(),
            Some(2148916238) => "Kinderkonto: ein Erwachsener muss es zur Familie hinzufügen".into(),
            _ => "Xbox hat die Anmeldung abgelehnt".into(),
        });
    }
    let identity = format!("XBL3.0 x={};{}", field(&xsts["DisplayClaims"]["xui"][0]["uhs"], "Xbox-Kennung")?, field(&xsts["Token"], "XSTS-Token")?);
    let (_, mc) = post(&format!("{SERVICES}/authentication/login_with_xbox"), json!({"identityToken": identity}))?;
    let token = field(&mc["access_token"], "Minecraft-Token")?.to_string();
    let profile = profile(&token).map_err(|_| "Auf diesem Konto gibt es kein Minecraft: Java Edition".to_string())?;
    let account = Account {
        name: field(&profile["name"], "Name")?.into(),
        uuid: field(&profile["id"], "UUID")?.into(),
        expires: now() + mc["expires_in"].as_u64().unwrap_or(86400),
        refresh: field(&oauth["refresh_token"], "Aktualisierungstoken")?.into(),
        token,
    };
    store_account(&account)?;
    Ok(account)
}

pub fn profile(token: &str) -> Result<Value> {
    AGENT
        .get(format!("{SERVICES}/minecraft/profile"))
        .header("Authorization", format!("Bearer {token}"))
        .call()
        .ctx(tr("Profil"))?
        .body_mut()
        .read_json()
        .ctx(tr("Profil"))
}

pub fn skin_url(token: &str) -> Result<Option<(String, bool)>> {
    let p = profile(token)?;
    Ok(p["skins"].as_array().and_then(|s| s.iter().find(|s| s["state"] == "ACTIVE")).and_then(|s| {
        let url = s["url"].as_str()?.replacen("http://", "https://", 1);
        Some((url, s["variant"].as_str().is_some_and(|v| v.eq_ignore_ascii_case("slim"))))
    }))
}

pub fn upload_skin(token: &str, png: &[u8], slim: bool) -> Result<()> {
    let size = png.get(16..24).map(|d| (u32::from_be_bytes(d[..4].try_into().unwrap()), u32::from_be_bytes(d[4..].try_into().unwrap())));
    if !png.starts_with(b"\x89PNG") || !matches!(size, Some((64, 64 | 32))) {
        return Err(tr("Ein Skin ist ein PNG mit 64x64 oder 64x32 Pixeln").into());
    }
    let boundary = "kecks-skin-boundary-7f3a9c";
    let variant = if slim { "slim" } else { "classic" };
    let mut body = format!(
        "--{boundary}\r\nContent-Disposition: form-data; name=\"variant\"\r\n\r\n{variant}\r\n--{boundary}\r\nContent-Disposition: form-data; name=\"file\"; filename=\"skin.png\"\r\nContent-Type: image/png\r\n\r\n"
    )
    .into_bytes();
    body.extend_from_slice(png);
    body.extend_from_slice(format!("\r\n--{boundary}--\r\n").as_bytes());
    AGENT
        .post(format!("{SERVICES}/minecraft/profile/skins"))
        .header("Authorization", format!("Bearer {token}"))
        .header("Content-Type", format!("multipart/form-data; boundary={boundary}"))
        .send(&body[..])
        .ctx(tr("Skin hochladen"))?;
    Ok(())
}

pub fn reset_skin(token: &str) -> Result<()> {
    AGENT
        .delete(format!("{SERVICES}/minecraft/profile/skins/active"))
        .header("Authorization", format!("Bearer {token}"))
        .call()
        .ctx(tr("Skin zurücksetzen"))?;
    Ok(())
}
