use serde::{ Deserialize, Serialize };

#[derive(Default, Clone, Serialize, Deserialize)]
pub struct SignUpFormModel {
    username: String,
    password: String,
}

impl SignUpFormModel {
    pub fn new(username: String, password: String) -> SignUpFormModel {
        SignUpFormModel {
            username,
            password,
        }
    }
}
