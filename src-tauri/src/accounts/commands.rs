use serde::Serialize;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayerProfile {
    pub name: String,
    pub uuid: String,
    pub skin_url: String,
    pub avatar_url: String,
}

#[derive(serde::Deserialize)]
struct MojangProfile { id: String, name: String }

#[tauri::command]
pub async fn lookup_player_profile(username: String) -> Result<PlayerProfile, String> {
    let username = username.trim().to_string();
    if !(3..=16).contains(&username.len()) || !username.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
        return Err("Ник должен содержать 3–16 символов: латинские буквы, цифры или _".into());
    }
    let url = format!("https://api.mojang.com/users/profiles/minecraft/{username}");
    let response = reqwest::Client::new().get(url).send().await.map_err(|e| format!("Не удалось связаться с Mojang: {e}"))?;
    if response.status() == reqwest::StatusCode::NOT_FOUND { return Err("Игрок с таким ником не найден.".into()); }
    if !response.status().is_success() { return Err(format!("Mojang API вернул HTTP {}", response.status())); }
    let profile: MojangProfile = response.json().await.map_err(|e| format!("Некорректный ответ Mojang: {e}"))?;
    let uuid = profile.id;
    Ok(PlayerProfile {
        name: profile.name,
        skin_url: format!("https://crafatar.com/renders/body/{uuid}?overlay=true&scale=8"),
        avatar_url: format!("https://crafatar.com/avatars/{uuid}?overlay=true&size=128"),
        uuid,
    })
}
