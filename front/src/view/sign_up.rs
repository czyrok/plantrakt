use std::sync::Arc;

use sycamore::component::Props;
use sycamore::prelude::*;
use sycamore_router::navigate;

use crate::component::header::HeaderComponentConnexionButtonType;
use crate::model::form::sign_up::SignUpFormModel;
use crate::model::response::error::ErrorResponseModel;
use crate::service::auth::AuthService;
use super::super::component::layout::centered::form::FormCenteredLayoutComponent;
use super::super::component::form::field::FieldFormComponent;
use super::super::component::form::text_input::TextInputFormComponent;
use super::super::component::icon::input::InputIconComponentType;
use super::super::component::button::accentuation::AccentuationButtonComponentProperties;
use super::super::component::link::basic::BasicLinkComponentProperties;

#[component]
pub fn SignUpView<G: Html>() -> View<G> {
    let auth_service = use_context::<ReadSignal<AuthService>>();

    let is_component_init = create_signal(false);
    let form_error_result_thread: Signal<ErrorResponseModel> = create_signal(
        ErrorResponseModel::default()
    );
    let username_thread = create_signal("".to_string());
    let password_thread = create_signal("".to_string());
    let validate_form_thread: Signal<()> = create_signal(());

    let form_cancel_link_properties = <BasicLinkComponentProperties as Props>
        ::builder()
        .text(*create_signal("Déjà un compte ?".to_string()))
        .link_path(*create_signal("/login".to_string()))
        .build();
    let form_validate_button_properties = <AccentuationButtonComponentProperties<G> as Props>
        ::builder()
        .text(*create_signal("Créer le compte".to_string()))
        .on_click_thread(validate_form_thread)
        .build();

    let on_form_data_result = move |_| {
        navigate("/login");
    };

    let on_form_error_result = move |form_error_result: ErrorResponseModel| {
        form_error_result_thread.set(form_error_result);
    };

    create_effect(move || {
        validate_form_thread.track();

        if is_component_init.get_clone_untracked() == false {
            return;
        }

        form_error_result_thread.set(ErrorResponseModel::default());

        let username = username_thread.get_clone_untracked();
        let password = password_thread.get_clone_untracked();

        let sign_up_form = SignUpFormModel::new(username, password);

        auth_service
            .get_clone_untracked()
            .sign_up(
                &sign_up_form,
                Some(Arc::new(Box::new(on_form_data_result))),
                Some(Arc::new(Box::new(on_form_error_result)))
            )
    });

    let error_message_thread = create_memo(move || form_error_result_thread.get_clone().message);

    is_component_init.set(true);

    // prettier-ignore
    view! {
        FormCenteredLayoutComponent(
            title=*create_signal("Création d'un compte".to_string()),
            cancel_link_properties=form_cancel_link_properties,
            validate_button_properties=form_validate_button_properties,
            header_connexion_button_type=*create_signal(HeaderComponentConnexionButtonType::Hide),
            error_message_thread=error_message_thread
        ) {
            FieldFormComponent(label_text=*create_signal("Identifiant".to_string())) {
                TextInputFormComponent(
                    input_icon_type=InputIconComponentType::People,
                    attr:autocomplete="username",
                    bind:value=username_thread
                )
            }
            FieldFormComponent(label_text=*create_signal("Mot de passe".to_string())) {
                TextInputFormComponent(
                    input_icon_type=InputIconComponentType::Password,
                    attr:type="password",
                    attr:autocomplete="new-password",
                    bind:value=password_thread
                )
            }
        }
    }
}
