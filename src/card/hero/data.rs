//! What the hero card shows about a person: the name, the bio, the city and
//! the profile photo.

use serde_json::Value;

/// A GitHub profile, as far as the hero card needs it.
#[derive(Clone, Debug, Default, Eq, PartialEq, serde::Serialize)]
pub struct HeroData {
    pub login: String,
    /// The profile name ("Neev"), when the person set one.
    pub name: Option<String>,
    /// The short bio.
    pub bio: Option<String>,
    /// The city, as typed on the profile.
    pub location: Option<String>,
    /// The encoded profile photo (PNG, JPEG, GIF or WebP), when it was fetched.
    #[serde(skip)]
    pub avatar: Option<Vec<u8>>,
}

fn text(value: &Value) -> Option<String> {
    value
        .as_str()
        .map(|text| text.split_whitespace().collect::<Vec<_>>().join(" "))
        .filter(|text| !text.is_empty())
}

impl HeroData {
    /// Reads the answer of `GET /users/{login}`. `None` when it has no login.
    pub fn from_json(user: &Value) -> Option<Self> {
        Some(Self {
            login: text(&user["login"])?,
            name: text(&user["name"]),
            bio: text(&user["bio"]),
            location: text(&user["location"]),
            avatar: None,
        })
    }

    /// The photo's address in `GET /users/{login}`, sized for the card.
    pub fn avatar_url(user: &Value) -> Option<String> {
        let url = user["avatar_url"].as_str()?;
        if !url.starts_with("https://") {
            return None;
        }
        let separator = if url.contains('?') { '&' } else { '?' };
        Some(format!("{url}{separator}s=400"))
    }

    pub fn with_avatar(self, avatar: Vec<u8>) -> Self {
        Self {
            avatar: Some(avatar),
            ..self
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn reads_the_profile() {
        let user = json!({
            "login": "neevbuilds",
            "name": "Neev",
            "bio": "I build  cinematic\nwebsites",
            "location": "Bengaluru, India",
            "avatar_url": "https://avatars.githubusercontent.com/u/1?v=4",
        });
        let data = HeroData::from_json(&user).unwrap();
        assert_eq!(data.login, "neevbuilds");
        assert_eq!(data.name.as_deref(), Some("Neev"));
        assert_eq!(data.bio.as_deref(), Some("I build cinematic websites"));
        assert_eq!(data.location.as_deref(), Some("Bengaluru, India"));
        assert_eq!(
            HeroData::avatar_url(&user).as_deref(),
            Some("https://avatars.githubusercontent.com/u/1?v=4&s=400")
        );
    }

    #[test]
    fn empty_fields_are_none() {
        let data =
            HeroData::from_json(&json!({ "login": "a", "name": null, "bio": "  " })).unwrap();
        assert_eq!((data.name, data.bio, data.location), (None, None, None));
        assert!(HeroData::from_json(&json!({})).is_none());
    }

    #[test]
    fn only_https_photos_are_fetched() {
        assert_eq!(
            HeroData::avatar_url(&json!({ "avatar_url": "http://x/y" })),
            None
        );
        assert_eq!(HeroData::avatar_url(&json!({})), None);
        assert_eq!(
            HeroData::avatar_url(&json!({ "avatar_url": "https://x/y" })).as_deref(),
            Some("https://x/y?s=400")
        );
    }
}
