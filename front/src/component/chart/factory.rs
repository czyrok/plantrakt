use charts_rs::LineChart;
use sycamore::prelude::*;
use sycamore::component::Props;

use crate::model::device_data_type::DeviceDataTypeModel;
use crate::component::chart::line::LineChartComponent;
use crate::tool::chart::{ make_celsius_line_chart, make_lux_line_chart, make_percent_line_chart };
use crate::component::chart::line::LineChartComponentProperties;

#[derive(Props)]
pub struct FactoryChartComponentProperties {
    device_data_type: DeviceDataTypeModel,
}

#[component]
pub fn FactoryChartComponent<G: Html>(properties: FactoryChartComponentProperties) -> View<G> {
    let mut line_chart_title = "".to_string();
    let mut line_chart: Option<LineChart> = None;

    match properties.device_data_type.data_type.as_str() {
        "TEMPERATURE" => {
            line_chart_title = "Température".to_string();
        }
        "GROUND_HUMIDITY" => {
            line_chart_title = "Humidité du sol".to_string();
        }
        "LUMINOSITY" => {
            line_chart_title = "Luminosité".to_string();
        }
        "WATER_LEVEL" => {
            line_chart_title = "Niveau de l'eau".to_string();
        }
        _ => (),
    }

    match properties.device_data_type.value_type.as_str() {
        "PERCENT" => {
            let temperature_line_chart: LineChart = make_percent_line_chart(
                vec![
                    (
                        line_chart_title.as_str(),
                        properties.device_data_type.get_chart_series_data(),
                    ).into()
                ],
                properties.device_data_type.get_chart_x_axis_data()
            );

            line_chart = Some(temperature_line_chart);
        }
        "CELSIUS" => {
            let humidity_line_chart: LineChart = make_celsius_line_chart(
                vec![
                    (
                        line_chart_title.as_str(),
                        properties.device_data_type.get_chart_series_data(),
                    ).into()
                ],
                properties.device_data_type.get_chart_x_axis_data()
            );

            line_chart = Some(humidity_line_chart);
        }
        "LUX" => {
            let luminosity_line_chart: LineChart = make_lux_line_chart(
                vec![
                    (
                        line_chart_title.as_str(),
                        properties.device_data_type.get_chart_series_data(),
                    ).into()
                ],
                properties.device_data_type.get_chart_x_axis_data()
            );

            line_chart = Some(luminosity_line_chart);
        }
        _ => (),
    }

    let mut line_chart_properties: Option<LineChartComponentProperties> = None;
    if let Some(line_chart) = line_chart {
        let line_chart_properties2 = <LineChartComponentProperties as Props>
            ::builder()
            .title(*create_signal(line_chart_title))
            .line_chart(line_chart)
            .build();

        line_chart_properties = Some(line_chart_properties2);
    }

    let mut instantiated_line_chart: Option<View<G>> = None;
    if let Some(line_chart_properties) = line_chart_properties {
        instantiated_line_chart = Some(LineChartComponent(line_chart_properties));
    }

    // prettier-ignore
    view! {
        (instantiated_line_chart)
    }
}
