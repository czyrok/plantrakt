use std::sync::Arc;

use chrono::Local;
use sycamore::component::Props;
use sycamore::prelude::*;
use sycamore_router::navigate;
use crate::component::button::accentuation::AccentuationButtonComponentProperties;
use crate::component::button::danger_icon::DangerIconButtonComponentProperties;
use crate::component::button::primary::PrimaryButtonComponentProperties;
use crate::component::chart::factory::FactoryChartComponent;
use crate::component::content::charts::ChartsContentComponentProperties;
use crate::component::hierarchy::{ HierarchyComponentProperties, PartHierarchyComponent };
use crate::component::icon::button::ButtonIconComponentType;
use crate::component::layout::item::list::ListItemLayoutComponent;
use crate::model::device::DeviceModel;
use crate::model::device_data_type::DeviceDataTypeModel;
use crate::model::response::error::ErrorResponseModel;
use crate::service::device::DeviceService;

#[component(inline_props)]
pub fn ShowMyDeviceView<G: Html>(device_uuid: ReadSignal<String>) -> View<G> {
    let is_component_init = create_signal(false);

    let device_service = use_context::<ReadSignal<DeviceService>>();

    let device_thread = create_signal(DeviceModel::default());
    let device_uuid_thread = create_memo(move || { device_thread.get_clone().uuid });
    let device_name_thread = create_memo(move || { device_thread.get_clone().name });
    let device_data_thread: ReadSignal<Vec<DeviceDataTypeModel>> = create_memo(move || {
        let device_data = device_thread.get_clone().data;

        if let Some(device_data) = device_data {
            return device_data;
        }

        vec![]
    });
    let device_page_path_thread = create_memo(move || {
        let device_uuid = device_thread.get_clone().uuid;

        format!("/my-devices/{device_uuid}")
    });
    let device_synchronisation_page_path_thread = create_memo(move || {
        let device_uuid = device_thread.get_clone().uuid;

        format!("/my-devices/{device_uuid}/synchronize")
    });
    let current_page_hierarchy_parts_thread = *create_signal(
        vec![
            PartHierarchyComponent {
                name: *create_signal("Mes appareils".to_string()),
                link_path: *create_signal("/my-devices".to_string()),
            },
            PartHierarchyComponent {
                name: device_name_thread,
                link_path: device_page_path_thread,
            }
        ]
    );
    let on_delete_device_thread: Signal<()> = create_signal(());
    let on_plant_watering_device_thread: Signal<()> = create_signal(());
    let error_result_thread: Signal<ErrorResponseModel> = create_signal(
        ErrorResponseModel::default()
    );

    let hierarchy_properties = <HierarchyComponentProperties as Props>
        ::builder()
        .parts(current_page_hierarchy_parts_thread)
        .build();
    let delete_button_properties = <DangerIconButtonComponentProperties<G> as Props>
        ::builder()
        .button_icon_type(ButtonIconComponentType::Delete)
        .on_click_thread(on_delete_device_thread)
        .build();
    let intermediate_button_properties = <PrimaryButtonComponentProperties<G> as Props>
        ::builder()
        .text(*create_signal("Synchroniser".to_string()))
        .link_path(device_synchronisation_page_path_thread)
        .build();
    let add_button_properties = <AccentuationButtonComponentProperties<G> as Props>
        ::builder()
        .text(*create_signal("Arroser".to_string()))
        .on_click_thread(on_plant_watering_device_thread)
        .build();
    let charts_content_properties = <ChartsContentComponentProperties<G> as Props>
        ::builder()
        .build();

    let on_error_result = move |error_result: ErrorResponseModel| {
        error_result_thread.set(error_result);
    };

    create_effect(move || {
        on_plant_watering_device_thread.track();

        if is_component_init.get_clone_untracked() == false {
            return;
        }

        error_result_thread.set(ErrorResponseModel::default());

        let device_uuid = device_uuid_thread.get_clone_untracked();

        device_service
            .get_clone_untracked()
            .trigger_device_water(device_uuid, None, Some(Arc::new(Box::new(on_error_result))));
    });

    let on_delete_data_result = move |_| {
        navigate("/my-devices");
    };

    create_effect(move || {
        on_delete_device_thread.track();

        if is_component_init.get_clone_untracked() == false {
            return;
        }

        error_result_thread.set(ErrorResponseModel::default());

        let device_uuid = device_uuid_thread.get_clone_untracked();

        device_service
            .get_clone_untracked()
            .delete_device(
                device_uuid,
                Some(Arc::new(Box::new(on_delete_data_result))),
                Some(Arc::new(Box::new(on_error_result)))
            );
    });

    let on_get_data_result = move |get_data_result: DeviceModel| {
        device_thread.set(get_data_result);
    };

    device_service
        .get_clone_untracked()
        .get_device(
            device_uuid.get_clone_untracked(),
            Some(Arc::new(Box::new(on_get_data_result))),
            Some(Arc::new(Box::new(on_error_result)))
        );

    let displayed_title_thread = create_memo(move || { device_thread.get_clone().name });
    let displayed_last_triggering_thread = create_memo(move || {
        let device = device_thread.get_clone();

        if let Some(last_triggering) = device.last_triggering {
            let formatted_last_triggering = last_triggering
                .with_timezone(&Local)
                .format("%d/%m/%Y");

            return format!("Dernier déclenchement le {formatted_last_triggering}");
        }

        "Jamais déclenché".to_string()
    });

    let error_message_thread = create_memo(move || error_result_thread.get_clone().message);

    is_component_init.set(true);

    // prettier-ignore
    view! {
        ListItemLayoutComponent(
            hierarchy_properties=hierarchy_properties,
            title=displayed_title_thread,
            delete_button_properties=delete_button_properties,
            intermediate_button_properties=intermediate_button_properties,
            add_button_properties=add_button_properties,
            charts_content_properties=charts_content_properties,
            comment=displayed_last_triggering_thread,
            error_message_thread=error_message_thread
        ) {
            Indexed(
                iterable=device_data_thread,
                view=|device_data_type| view! {
                    FactoryChartComponent(device_data_type=device_data_type)
                },
            )
        }
    }
}
