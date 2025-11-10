use std::sync::Arc;
use sycamore::reactive::{ create_effect, create_memo, create_signal, ReadSignal, Signal };

use crate::{
    model::{
        dummy::DummyModel,
        form::{ login::LoginFormModel, sign_up::SignUpFormModel },
        response::{ error::ErrorResponseModel, login::LoginReponseModel },
    },
    service::api::ApiService,
};

#[derive(Clone)]
pub struct AuthService {
    api_service: Arc<ApiService>,
    pub auth_token: Signal<String>,
    pub is_current_user_connected: ReadSignal<bool>,
}

impl AuthService {
    pub fn new(api_service: Arc<ApiService>) -> AuthService {
        let auth_token = create_signal("".to_string());

        let is_current_user_connected = create_memo(
            move || auth_token.get_clone().is_empty() == false
        );

        let cloned_api_service = api_service.clone();

        create_effect(move || {
            let is_current_user_connected = is_current_user_connected.get_clone();

            if is_current_user_connected == true {
                let auth_token = auth_token.get_clone_untracked();
                let mut active_headers = cloned_api_service.active_headers.get_clone_untracked();

                ApiService::set_bearer_token_authorization(&mut active_headers, auth_token);
                cloned_api_service.active_headers.set(active_headers);
            } else {
                let mut active_headers = cloned_api_service.active_headers.get_clone_untracked();

                ApiService::remove_bearer_token_authorization(&mut active_headers);
                cloned_api_service.active_headers.set(active_headers);
            }
        });

        AuthService {
            api_service: api_service,
            auth_token,
            is_current_user_connected,
        }
    }

    pub fn login(
        &self,
        login_form: &LoginFormModel,
        on_data_result_callback: Option<Arc<Box<dyn Fn(LoginReponseModel) + 'static>>>,
        on_error_result_callback: Option<Arc<Box<dyn Fn(ErrorResponseModel) + 'static>>>
    ) {
        self.api_service.post(
            "/users/credentials",
            on_data_result_callback,
            on_error_result_callback,
            login_form
        );
    }

    pub fn sign_up(
        &self,
        sign_up_form: &SignUpFormModel,
        on_data_result_callback: Option<Arc<Box<dyn Fn(DummyModel) + 'static>>>,
        on_error_result_callback: Option<Arc<Box<dyn Fn(ErrorResponseModel) + 'static>>>
    ) {
        self.api_service.post(
            "/users",
            on_data_result_callback,
            on_error_result_callback,
            sign_up_form
        );
    }
}
