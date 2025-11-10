use std::sync::Arc;

use crate::{
    model::{
        device::DeviceModel,
        dummy::DummyModel,
        response::{
            device_synchronisation::DeviceSynchronisationResponseModel,
            devices::DevicesResponseModel,
            error::ErrorResponseModel,
        },
    },
    service::api::ApiService,
};

#[derive(Clone)]
pub struct DeviceService {
    api_service: Arc<ApiService>,
}

impl DeviceService {
    pub fn new(api_service: Arc<ApiService>) -> DeviceService {
        DeviceService {
            api_service,
        }
    }

    pub fn get_devices(
        &self,
        on_data_result_callback: Option<Arc<Box<dyn Fn(DevicesResponseModel) + 'static>>>,
        on_error_result_callback: Option<Arc<Box<dyn Fn(ErrorResponseModel) + 'static>>>
    ) {
        self.api_service.get("/devices", on_data_result_callback, on_error_result_callback);
    }

    pub fn get_device(
        &self,
        device_uuid: String,
        on_data_result_callback: Option<Arc<Box<dyn Fn(DeviceModel) + 'static>>>,
        on_error_result_callback: Option<Arc<Box<dyn Fn(ErrorResponseModel) + 'static>>>
    ) {
        let device_get_path = format!("/devices/{device_uuid}?device_sensor_data_limit=8");

        self.api_service.get(&device_get_path, on_data_result_callback, on_error_result_callback);
    }

    pub fn new_device_draft(
        &self,
        on_data_result_callback: Option<
            Arc<Box<dyn Fn(DeviceSynchronisationResponseModel) + 'static>>
        >,
        on_error_result_callback: Option<Arc<Box<dyn Fn(ErrorResponseModel) + 'static>>>
    ) {
        self.api_service.post(
            "/devices/drafts",
            on_data_result_callback,
            on_error_result_callback,
            &DummyModel::default()
        );
    }

    pub fn create_draft_for_existing_device(
        &self,
        device_uuid: String,
        on_data_result_callback: Option<
            Arc<Box<dyn Fn(DeviceSynchronisationResponseModel) + 'static>>
        >,
        on_error_result_callback: Option<Arc<Box<dyn Fn(ErrorResponseModel) + 'static>>>
    ) {
        let device_draft_creation_path = format!("/devices/{device_uuid}/drafts");

        self.api_service.post(
            &device_draft_creation_path,
            on_data_result_callback,
            on_error_result_callback,
            &DummyModel::default()
        );
    }

    pub fn delete_device(
        &self,
        device_uuid: String,
        on_data_result_callback: Option<Arc<Box<dyn Fn(DummyModel) + 'static>>>,
        on_error_result_callback: Option<Arc<Box<dyn Fn(ErrorResponseModel) + 'static>>>
    ) {
        let device_deletion_path = format!("/devices/{device_uuid}");

        self.api_service.delete(
            &device_deletion_path,
            on_data_result_callback,
            on_error_result_callback,
            &DummyModel::default()
        );
    }

    pub fn trigger_device_led_flash(
        &self,
        device_uuid: String,
        on_data_result_callback: Option<Arc<Box<dyn Fn(DummyModel) + 'static>>>,
        on_error_result_callback: Option<Arc<Box<dyn Fn(ErrorResponseModel) + 'static>>>
    ) {
        let device_led_flash_path = format!("/devices/{device_uuid}/leds");

        self.api_service.post(
            &device_led_flash_path,
            on_data_result_callback,
            on_error_result_callback,
            &DummyModel::default()
        );
    }

    pub fn trigger_device_water(
        &self,
        device_uuid: String,
        on_data_result_callback: Option<Arc<Box<dyn Fn(DummyModel) + 'static>>>,
        on_error_result_callback: Option<Arc<Box<dyn Fn(ErrorResponseModel) + 'static>>>
    ) {
        let device_water_path = format!("/devices/{device_uuid}/plants");

        self.api_service.post(
            &device_water_path,
            on_data_result_callback,
            on_error_result_callback,
            &DummyModel::default()
        );
    }
}
