mod component;
mod tool;
mod view;
mod model;
mod service;

extern crate reqwest_wasm;
extern crate web_sys;
extern crate console_error_panic_hook;

use service::api::ApiService;
use service::auth::AuthService;
use service::device::DeviceService;
use std::panic;
use std::sync::Arc;
use sycamore::prelude::*;
use sycamore_router::{ HistoryIntegration, Router };

use view::routing::RoutingView;
use view::home::HomeView;
use view::not_found::NotFoundView;
use view::login::LoginView;
use view::sign_up::SignUpView;
use view::show_my_devices::ShowMyDevicesView;
use view::synchronize_device::SynchronizeDeviceView;
use view::show_my_device::ShowMyDeviceView;

#[component]
fn App<G: Html, 'api_service>() -> View<G> {
    let api_service = Arc::new(ApiService::new());
    let auth_service = *create_signal(AuthService::new(api_service.clone()));
    let device_service = *create_signal(DeviceService::new(api_service.clone()));

    provide_context(auth_service);
    provide_context(device_service);

    // prettier-ignore
    view! {
        Router(
            integration=HistoryIntegration::new(),
            view=|route: ReadSignal<RoutingView>| {
                view! {
                    (match route.get_clone() {
                        RoutingView::Home => view! {
                            HomeView
                        },
                        RoutingView::Login => view! {
                            LoginView
                        },
                        RoutingView::SignUp => view! {
                            SignUpView
                        },
                        RoutingView::ShowMyDevices => view! {
                            ShowMyDevicesView
                        },
                        RoutingView::SynchronizeDevice => view! {
                            SynchronizeDeviceView
                        },
                        RoutingView::ShowMyDevice(device_uuid) => view! {
                            ShowMyDeviceView(device_uuid=*create_signal(device_uuid))
                        },
                        RoutingView::SynchronizeExistingDevice(device_uuid) => view! {
                            SynchronizeDeviceView(device_uuid=*create_signal(device_uuid))
                        },
                        RoutingView::NotFound => view! {
                            NotFoundView
                        },
                    })
                }
            }
        )
    }
}

fn main() {
    wasm_logger::init(wasm_logger::Config::default());
    panic::set_hook(Box::new(console_error_panic_hook::hook));

    sycamore::render(App);
}
