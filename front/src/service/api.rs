use std::sync::Arc;
use reqwest_wasm::header::{ HeaderMap, HeaderValue, AUTHORIZATION };
use reqwest_wasm::StatusCode;
use reqwest_wasm::{ Client, RequestBuilder };
use serde::{ Deserialize, Serialize };
use serde_json::from_str;
use sycamore::reactive::{ create_signal, Signal };
use sycamore_router::navigate_replace;
use wasm_bindgen_futures::spawn_local;
use web_sys::wasm_bindgen::UnwrapThrowExt;

#[derive(Clone)]
pub struct ApiService {
    api_base_url: String,
    http_client: Client,
    pub active_headers: Signal<HeaderMap>,
}

impl ApiService {
    pub fn new() -> ApiService {
        let current_base_url = web_sys::window().unwrap().origin();

        let api_base_url = format!("{current_base_url}/api");

        ApiService {
            api_base_url,
            http_client: reqwest_wasm::Client::new(),
            active_headers: create_signal(HeaderMap::new()),
        }
    }

    pub fn set_bearer_token_authorization(headers: &mut HeaderMap, token: String) {
        let bearer_token = format!("Bearer {token}");

        let authorization_header_value = HeaderValue::from_str(bearer_token.as_str()).unwrap();

        headers.insert(AUTHORIZATION, authorization_header_value);
    }

    pub fn remove_bearer_token_authorization(headers: &mut HeaderMap) {
        headers.remove(AUTHORIZATION);
    }

    pub fn generate_final_url(&self, path: &str) -> String {
        let final_url = format!("{}{}", self.api_base_url, path);

        final_url
    }

    pub fn make_request<TCorrectResponse, TErrorResponse>(
        &self,
        request_builder: RequestBuilder,
        on_data_result_callback: Option<Arc<Box<dyn Fn(TCorrectResponse) + 'static>>>,
        on_error_result_callback: Option<Arc<Box<dyn Fn(TErrorResponse) + 'static>>>
    )
        where
            TCorrectResponse: Default,
            TCorrectResponse: 'static,
            TCorrectResponse: for<'de> Deserialize<'de>,
            TErrorResponse: Default,
            TErrorResponse: 'static,
            TErrorResponse: for<'de> Deserialize<'de>
    {
        let cloned_active_headers = self.active_headers.get_clone();
        let cloned_on_data_result_callback = on_data_result_callback.clone();
        let cloned_on_error_result_callback = on_error_result_callback.clone();

        spawn_local(async move {
            let response = request_builder.headers(cloned_active_headers).send().await.unwrap();

            let error_result = response.error_for_status_ref().map(|_| ());

            match error_result {
                Ok(_) => {
                    let response_data = response.text().await.unwrap();

                    if response_data.is_empty() {
                        let empty_response = TCorrectResponse::default();

                        if let Some(on_data_result_callback) = cloned_on_data_result_callback {
                            (*on_data_result_callback)(empty_response);
                        }

                        return;
                    }

                    let parsed_response_data = from_str::<TCorrectResponse>(
                        &response_data
                    ).unwrap();

                    if let Some(on_data_result_callback) = cloned_on_data_result_callback {
                        (*on_data_result_callback)(parsed_response_data);
                    }
                }
                Err(error) => {
                    let parsed_response_error = response
                        .json::<TErrorResponse>().await
                        .unwrap_or_default();

                    if let Some(on_error_result_callback) = cloned_on_error_result_callback.clone() {
                        (*on_error_result_callback)(parsed_response_error);
                    }

                    if let Some(error_status) = error.status() {
                        if error_status == StatusCode::UNAUTHORIZED {
                            navigate_replace("/login");
                        }
                    }
                }
            }
        });
    }

    pub fn get<TCorrectResponse, TErrorResponse>(
        &self,
        path: &str,
        on_data_result_callback: Option<Arc<Box<dyn Fn(TCorrectResponse) + 'static>>>,
        on_error_result_callback: Option<Arc<Box<dyn Fn(TErrorResponse) + 'static>>>
    )
        where
            TCorrectResponse: Default,
            TCorrectResponse: 'static,
            TCorrectResponse: for<'de> Deserialize<'de>,
            TErrorResponse: Default,
            TErrorResponse: 'static,
            TErrorResponse: for<'de> Deserialize<'de>
    {
        let final_url = self.generate_final_url(path);

        let request_builder = self.http_client.get(final_url);

        self.make_request(request_builder, on_data_result_callback, on_error_result_callback);
    }

    pub fn post<TCorrectResponse, TErrorResponse, TBody>(
        &self,
        path: &str,
        on_data_result_callback: Option<Arc<Box<dyn Fn(TCorrectResponse) + 'static>>>,
        on_error_result_callback: Option<Arc<Box<dyn Fn(TErrorResponse) + 'static>>>,
        body: &TBody
    )
        where
            TCorrectResponse: 'static,
            TCorrectResponse: Default,
            TCorrectResponse: for<'de> Deserialize<'de>,
            TErrorResponse: Default,
            TErrorResponse: 'static,
            TErrorResponse: for<'de> Deserialize<'de>,
            TBody: Serialize
    {
        let final_url = self.generate_final_url(path);

        let request_builder = self.http_client.post(final_url).json(body);

        self.make_request(request_builder, on_data_result_callback, on_error_result_callback);
    }

    pub fn patch<TCorrectResponse, TErrorResponse, TBody>(
        &self,
        path: &str,
        on_data_result_callback: Option<Arc<Box<dyn Fn(TCorrectResponse) + 'static>>>,
        on_error_result_callback: Option<Arc<Box<dyn Fn(TErrorResponse) + 'static>>>,
        body: &TBody
    )
        where
            TCorrectResponse: 'static,
            TCorrectResponse: Default,
            TCorrectResponse: for<'de> Deserialize<'de>,
            TErrorResponse: Default,
            TErrorResponse: 'static,
            TErrorResponse: for<'de> Deserialize<'de>,
            TBody: Serialize
    {
        let final_url = self.generate_final_url(path);

        let request_builder = self.http_client.patch(final_url).json(body);

        self.make_request(request_builder, on_data_result_callback, on_error_result_callback);
    }

    pub fn delete<TCorrectResponse, TErrorResponse, TBody>(
        &self,
        path: &str,
        on_data_result_callback: Option<Arc<Box<dyn Fn(TCorrectResponse) + 'static>>>,
        on_error_result_callback: Option<Arc<Box<dyn Fn(TErrorResponse) + 'static>>>,
        body: &TBody
    )
        where
            TCorrectResponse: 'static,
            TCorrectResponse: Default,
            TCorrectResponse: for<'de> Deserialize<'de>,
            TErrorResponse: Default,
            TErrorResponse: 'static,
            TErrorResponse: for<'de> Deserialize<'de>,
            TBody: Serialize
    {
        let final_url = self.generate_final_url(path);

        let request_builder = self.http_client.delete(final_url).json(body);

        self.make_request(request_builder, on_data_result_callback, on_error_result_callback);
    }
}
