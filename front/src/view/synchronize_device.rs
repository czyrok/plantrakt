use std::sync::Arc;

use sycamore::component::Props;
use sycamore::prelude::*;

use crate::model::response::error::ErrorResponseModel;
use crate::model::response::device_synchronisation::DeviceSynchronisationResponseModel;
use crate::service::device::DeviceService;
use super::super::component::layout::centered::comment_form::CommentFormCenteredLayoutComponent;
use super::super::component::button::accentuation::AccentuationButtonComponentProperties;
use super::super::component::link::basic::BasicLinkComponentProperties;

#[component(inline_props)]
pub fn SynchronizeDeviceView<G: Html>(device_uuid: Option<ReadSignal<String>>) -> View<G> {
    let device_service = use_context::<ReadSignal<DeviceService>>();

    let is_component_init = create_signal(false);
    let on_draft_post_error_result_thread: Signal<ErrorResponseModel> = create_signal(
        ErrorResponseModel::default()
    );
    let synchronisation_code_thread = create_signal("".to_string());
    let form_buttons_path_thread = create_signal("/my-devices".to_string());

    if let Some(device_uuid) = device_uuid {
        let device_uuid = device_uuid.get_clone_untracked();
        let form_validation_button_path = format!("/my-devices/{device_uuid}");

        form_buttons_path_thread.set(form_validation_button_path);
    }

    let form_cancel_link_properties = <BasicLinkComponentProperties as Props>
        ::builder()
        .text(*create_signal("Annuler".to_string()))
        .link_path(*form_buttons_path_thread)
        .build();
    let form_validate_button_properties = <AccentuationButtonComponentProperties<G> as Props>
        ::builder()
        .text(*create_signal("Continuer".to_string()))
        .link_path(*form_buttons_path_thread)
        .build();

    let on_draft_post_data_result = move |data_result: DeviceSynchronisationResponseModel| {
        synchronisation_code_thread.set(data_result.code);
    };

    let on_draft_post_error_result = move |error_result: ErrorResponseModel| {
        on_draft_post_error_result_thread.set(error_result);
    };

    if let Some(device_uuid) = device_uuid {
        device_service
            .get_clone_untracked()
            .create_draft_for_existing_device(
                device_uuid.get_clone_untracked(),
                Some(Arc::new(Box::new(on_draft_post_data_result))),
                Some(Arc::new(Box::new(on_draft_post_error_result)))
            );
    } else {
        device_service
            .get_clone_untracked()
            .new_device_draft(
                Some(Arc::new(Box::new(on_draft_post_data_result))),
                Some(Arc::new(Box::new(on_draft_post_error_result)))
            );
    }

    let error_message_thread = create_memo(
        move || on_draft_post_error_result_thread.get_clone().message
    );

    let diplayed_synchronisation_code_comment_thread = create_memo(move || {
        let synchronisation_code = synchronisation_code_thread.get_clone();

        if is_component_init.get_clone_untracked() == false {
            return "En cours de chargement".to_string();
        }

        let mut displayed_synchronisation_code_comment =
            "Le code à entrer sur l'appareil : ".to_string();

        let code_first_numbers = &synchronisation_code[..3].to_string();
        let code_last_numbers = &synchronisation_code[3..].to_string();

        displayed_synchronisation_code_comment.push_str(code_first_numbers);
        displayed_synchronisation_code_comment.push_str(" ");
        displayed_synchronisation_code_comment.push_str(code_last_numbers);

        return displayed_synchronisation_code_comment;
    });

    is_component_init.set(true);

    // prettier-ignore
    view! {
        CommentFormCenteredLayoutComponent(
            title=*create_signal("Synchronisation d'un appareil".to_string()),
            cancel_link_properties=form_cancel_link_properties,
            validate_button_properties=form_validate_button_properties,
            comment=diplayed_synchronisation_code_comment_thread,
            error_message_thread=error_message_thread,
        )
    }
}
