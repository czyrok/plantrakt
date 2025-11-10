use serde::{ Deserialize, Serialize };

#[derive(Default, Clone, Serialize, Deserialize)]
pub struct LoginFormModel {
    username: String,
    password: String,
}

impl LoginFormModel {
    pub fn new(username: String, password: String) -> LoginFormModel {
        LoginFormModel {
            username,
            password,
        }
    }
}
