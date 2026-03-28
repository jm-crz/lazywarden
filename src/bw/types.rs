use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VaultItem {
    pub id: String,
    pub name: String,
    pub folder_id: Option<String>,
    #[serde(rename = "type")]
    pub item_type: ItemType,
    pub login: Option<LoginData>,
    pub notes: Option<String>,
    pub fields: Option<Vec<CustomField>>,
}

#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LoginData {
    pub username: Option<String>,
    pub password: Option<String>,
    pub uris: Option<Vec<UriData>>,
}

#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
pub struct UriData {
    pub uri: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Folder {
    pub id: Option<String>,
    pub name: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Deserialize, Serialize)]
#[serde(try_from = "u8", into = "u8")]
pub enum ItemType {
    Login,
    SecureNote,
    Card,
    Identity,
}

impl TryFrom<u8> for ItemType {
    type Error = String;
    fn try_from(v: u8) -> Result<Self, Self::Error> {
        match v {
            1 => Ok(ItemType::Login),
            2 => Ok(ItemType::SecureNote),
            3 => Ok(ItemType::Card),
            4 => Ok(ItemType::Identity),
            _ => Err(format!("Unknown item type: {}", v)),
        }
    }
}

impl From<ItemType> for u8 {
    fn from(t: ItemType) -> u8 {
        match t {
            ItemType::Login => 1,
            ItemType::SecureNote => 2,
            ItemType::Card => 3,
            ItemType::Identity => 4,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CustomField {
    pub name: Option<String>,
    pub value: Option<String>,
    #[serde(rename = "type")]
    pub field_type: CustomFieldType,
}

#[derive(Debug, Clone, Copy, PartialEq, Deserialize, Serialize)]
#[serde(try_from = "u8", into = "u8")]
pub enum CustomFieldType {
    Text,
    Hidden,
    Boolean,
}

impl TryFrom<u8> for CustomFieldType {
    type Error = String;
    fn try_from(v: u8) -> Result<Self, Self::Error> {
        match v {
            0 => Ok(CustomFieldType::Text),
            1 => Ok(CustomFieldType::Hidden),
            2 => Ok(CustomFieldType::Boolean),
            _ => Err(format!("Unknown field type: {}", v)),
        }
    }
}

impl From<CustomFieldType> for u8 {
    fn from(t: CustomFieldType) -> u8 {
        match t {
            CustomFieldType::Text => 0,
            CustomFieldType::Hidden => 1,
            CustomFieldType::Boolean => 2,
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BwStatusInfo {
    pub status: String,
    pub server_url: Option<String>,
    pub user_email: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deserializes_login_item() {
        let json = r#"{
            "id": "abc123",
            "name": "GitHub",
            "folderId": "folder1",
            "type": 1,
            "login": {
                "username": "user@example.com",
                "password": "secret",
                "uris": [{"uri": "https://github.com"}]
            },
            "notes": null,
            "fields": null
        }"#;

        let item: VaultItem = serde_json::from_str(json).unwrap();
        assert_eq!(item.id, "abc123");
        assert_eq!(item.name, "GitHub");
        assert_eq!(item.item_type, ItemType::Login);
        let login = item.login.unwrap();
        assert_eq!(login.username.unwrap(), "user@example.com");
    }

    #[test]
    fn deserializes_custom_fields() {
        let json = r#"{
            "id": "def456",
            "name": "Note",
            "folderId": null,
            "type": 2,
            "login": null,
            "notes": "secret content",
            "fields": [
                {"name": "api_key", "value": "xyz", "type": 1}
            ]
        }"#;

        let item: VaultItem = serde_json::from_str(json).unwrap();
        let fields = item.fields.unwrap();
        assert_eq!(fields[0].field_type, CustomFieldType::Hidden);
        assert_eq!(fields[0].name.as_deref(), Some("api_key"));
    }

    #[test]
    fn deserializes_folder() {
        let json = r#"{"id": "f1", "name": "Work"}"#;
        let folder: Folder = serde_json::from_str(json).unwrap();
        assert_eq!(folder.name, "Work");
    }
}
