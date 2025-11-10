use charts_rs::LineChart;
use sycamore::prelude::*;

use crate::tool::chart::customize_line_chart;

#[derive(Props)]
pub struct LineChartComponentProperties {
    title: ReadSignal<String>,
    line_chart: LineChart,
}

#[component]
pub fn LineChartComponent<G: Html>(properties: LineChartComponentProperties) -> View<G> {
    let customized_line_chart = customize_line_chart(properties.line_chart);

    let line_chart_thread = create_signal(String::new());
    let line_chart_svg = customized_line_chart.svg().unwrap().clone();

    line_chart_thread.set(line_chart_svg.clone());

    // prettier-ignore
    view! {
        div (class="flex flex-col gap-chart-gap items-start justify-start shrink-0 relative overflow-hidden") {
            h2(class="text-chart-title text-left font-title-small-font-family text-title-small-font-size leading-title-small-line-height font-title-small-font-weight relative") {
                (properties.title.get_clone())
            }

            div(
                class="bg-chart-data-background rounded-chart-data-border-radius p-chart-data-padding flex flex-col gap-0 items-start justify-start shrink-0 relative",
                dangerously_set_inner_html=line_chart_thread.get_clone()
            )
        }
    }
}
