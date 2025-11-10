use sycamore::prelude::*;
use sycamore_router::navigate;
use crate::service::auth::AuthService;

use super::button::primary::PrimaryButtonComponent;

#[derive(Default, Clone)]
pub enum HeaderComponentConnexionButtonType {
    Hide,
    Login,
    #[default]
    Logout,
}

#[derive(Props)]
pub struct HeaderComponentProperties {
    connexion_button_type: ReadSignal<HeaderComponentConnexionButtonType>,
}

#[component]
pub fn HeaderComponent<G: Html>(properties: HeaderComponentProperties) -> View<G> {
    let auth_service: ReadSignal<AuthService> = use_context::<ReadSignal<AuthService>>();

    let on_logout_callback = move |_| {
        auth_service.get_clone_untracked().auth_token.set("".to_string());

        navigate("/");
    };

    // prettier-ignore
    view! {
        header(class="w-full pt-header-vertical-padding pr-header-horizontal-padding pb-header-vertical-padding pl-header-horizontal-padding flex flex-row items-center justify-between shrink-0 relative overflow-hidden") {
            a(
                class="text-header-title text-left font-other-app-name-font-family text-other-app-name-font-size leading-other-app-name-line-height font-other-app-name-font-weight relative",
                href="/"
            ) {
                "Plantrakt"
            }

            (match properties.connexion_button_type.get_clone() {
                HeaderComponentConnexionButtonType::Hide => view! {},
                HeaderComponentConnexionButtonType::Login => view! {
                    PrimaryButtonComponent(text=*create_signal("Se connecter".to_string()), link_path=*create_signal("/login".to_string()))
                },
                HeaderComponentConnexionButtonType::Logout => view! {
                    PrimaryButtonComponent(text=*create_signal("Se déconnecter".to_string()), on:click=on_logout_callback)
                },
            })
        }
    }
}
