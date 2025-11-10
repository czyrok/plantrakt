use std::sync::Arc;

use chrono::Local;
use sycamore::prelude::*;

use crate::component::icon::button::ButtonIconComponentType;
use crate::component::button::basic_icon::BasicIconButtonComponent;
use crate::component::button::danger_icon::DangerIconButtonComponent;
use crate::component::button::sort::SortButtonComponent;
use crate::model::device::DeviceModel;
use crate::model::response::error::ErrorResponseModel;
use crate::service::device::DeviceService;

#[derive(Props)]
pub struct DeviceCardComponentProperties {
    current_device: DeviceModel,
    devices_thread: Signal<Vec<DeviceModel>>,
    error_result_thread: Signal<ErrorResponseModel>,
}

#[component]
pub fn DeviceCardComponent<G: Html>(properties: DeviceCardComponentProperties) -> View<G> {
    let device_service = use_context::<ReadSignal<DeviceService>>();

    let current_device_uuid = *create_signal(properties.current_device.uuid);

    let on_error_result = move |error_result: ErrorResponseModel| {
        properties.error_result_thread.set(error_result);
    };

    let on_delete_data_result = move |_| {
        let current_device_uuid = current_device_uuid.get_clone_untracked();
        let mut devices = properties.devices_thread.get_clone_untracked();

        devices.retain(|device| device.uuid != current_device_uuid);

        properties.devices_thread.set(devices);
    };

    let on_delete_callback = move |_| {
        properties.error_result_thread.set(ErrorResponseModel::default());

        let current_device_uuid = current_device_uuid.get_clone_untracked();

        device_service
            .get_clone_untracked()
            .delete_device(
                current_device_uuid,
                Some(Arc::new(Box::new(on_delete_data_result))),
                Some(Arc::new(Box::new(on_error_result)))
            );
    };

    let on_led_flash_callback = move |_| {
        properties.error_result_thread.set(ErrorResponseModel::default());

        let current_device_uuid = current_device_uuid.get_clone_untracked();

        device_service
            .get_clone_untracked()
            .trigger_device_led_flash(
                current_device_uuid,
                None,
                Some(Arc::new(Box::new(on_error_result)))
            );
    };

    let mut readable_last_triggering = "Jamais".to_string();

    if let Some(last_triggering) = properties.current_device.last_triggering {
        readable_last_triggering = last_triggering
            .with_timezone(&Local)
            .format("%d/%m/%Y")
            .to_string();
    }

    let device_page_path = create_memo(move || {
        let current_device_uuid = current_device_uuid.get_clone();

        let mut device_page_path = "/my-devices/".to_string();

        device_page_path.push_str(&current_device_uuid);

        device_page_path
    });

    // prettier-ignore
    view! {
        div(class="w-full grid grid-cols-3 bg-card-background rounded-card-border-radius pt-card-vertical-padding pr-card-horizontal-padding pb-card-vertical-padding pl-card-horizontal-padding items-center shrink-0 relative overflow-hidden") {
            div(class="justify-start flex flex-row gap-card-left-part-gap items-center shrink-0 relative") {
                div(class="flex flex-col gap-0 items-center justify-start shrink-0 relative") {
                    SortButtonComponent(button_icon_type=ButtonIconComponentType::SortUp)
                    SortButtonComponent(button_icon_type=ButtonIconComponentType::SortDown)
                }

                a(
                    class="text-card-title text-left font-['OpenSans-Regular',_sans-serif] text-lg font-normal relative",
                    href=device_page_path.get_clone()
                ) {
                    (properties.current_device.name)
                }
            }

            span(class="text-center text-card-text text-left font-text-small-font-family text-text-small-font-size leading-text-small-line-height font-text-small-font-weight relative") {
                (readable_last_triggering)
            }

            div(class="justify-end flex flex-row gap-card-right-part-gap items-center shrink-0 relative") {
                /* TODOD à faire plus tard SwitchFormComponent */
                BasicIconButtonComponent(button_icon_type=ButtonIconComponentType::Light, on:click=on_led_flash_callback)
                DangerIconButtonComponent(button_icon_type=ButtonIconComponentType::Delete, on:click=on_delete_callback)
            }
        }
    }
}
