use std::sync::Arc;

use sycamore::component::Props;
use sycamore::prelude::*;
use crate::component::button::accentuation::AccentuationButtonComponentProperties;
use crate::component::card::device::DeviceCardComponent;
use crate::component::content::card_list::CardListContentComponentProperties;
use crate::component::layout::item::list::ListItemLayoutComponent;
use crate::component::pagination::PaginationComponentProperties;
use crate::model::device::DeviceModel;
use crate::model::response::devices::DevicesResponseModel;
use crate::model::response::error::ErrorResponseModel;
use crate::service::device::DeviceService;

#[component]
pub fn ShowMyDevicesView<G: Html>() -> View<G> {
    let device_service = use_context::<ReadSignal<DeviceService>>();

    let devices_thread: Signal<Vec<DeviceModel>> = create_signal(vec![]);
    let error_result_thread: Signal<ErrorResponseModel> = create_signal(
        ErrorResponseModel::default()
    );

    let pagination_properties = <PaginationComponentProperties as Props>
        ::builder()
        .current_page_index(create_signal(0))
        .total_page(create_signal(1))
        .build();
    let add_button_properties = <AccentuationButtonComponentProperties<G> as Props>
        ::builder()
        .text(*create_signal("Ajouter".to_string()))
        .link_path(*create_signal("/my-devices/synchronize".to_string()))
        .build();
    let card_list_content_properties = <CardListContentComponentProperties<G> as Props>
        ::builder()
        .column_titles(
            *create_signal(
                vec!["Nom".to_string(), "Dernier déclenchement".to_string(), "Gestion".to_string()]
            )
        )
        .build();

    let on_get_data_result = move |get_data_result: DevicesResponseModel| {
        devices_thread.set(get_data_result.devices);
    };

    let on_get_error_result = move |get_error_result: ErrorResponseModel| {
        error_result_thread.set(get_error_result);
    };

    device_service
        .get_clone_untracked()
        .get_devices(
            Some(Arc::new(Box::new(on_get_data_result))),
            Some(Arc::new(Box::new(on_get_error_result)))
        );

    let error_message_thread = create_memo(move || error_result_thread.get_clone().message);

    // prettier-ignore
    view! {
        ListItemLayoutComponent(
            pagination_properties=pagination_properties,
            title=*create_signal("Mes appareils".to_string()),
            add_button_properties=add_button_properties,
            card_list_content_properties=card_list_content_properties,
            error_message_thread=error_message_thread
        ) {
            Indexed(
                iterable=*devices_thread.clone(),
                view=move |device| view! {
                    DeviceCardComponent(
                        current_device=device,
                        devices_thread=devices_thread.clone(),
                        error_result_thread=error_result_thread
                    )
                },
            )
        }
    }
}
