use charts_rs::{ Align, Color, LineChart, Series };

pub static PRIMARY_COLOR_1: &str = "#B39188";
pub static PRIMARY_COLOR_4: &str = "#392E2C";
pub static BLACK_COLOR_2: &str = "#222426";

pub static DEFAULT_CHART_WIDTH: f32 = 500.0;
pub static DEFAULT_CHART_HEIGHT: f32 = 350.0;
pub static DEFAULT_FONT_NAME: &str = "Open Sans";

pub static DEFAULT_CHART_TEXT_COLOR: &str = BLACK_COLOR_2;
pub static DEFAULT_CHART_SERIES_COLOR: &str = PRIMARY_COLOR_4;
pub static DEFAULT_CHART_GRID_STROKE_COLOR: &str = PRIMARY_COLOR_1;
pub static DEFAULT_CHART_X_AXIS_STROKE_COLOR: &str = PRIMARY_COLOR_1;

pub static DEFAULT_CHART_TEXT_SIZE: f32 = 16.0;

pub fn customize_line_chart(mut line_chart: LineChart) -> LineChart {
    line_chart.width = DEFAULT_CHART_WIDTH;
    line_chart.height = DEFAULT_CHART_HEIGHT;

    line_chart.font_family = DEFAULT_FONT_NAME.to_string();

    line_chart.background_color = Color::transparent();
    line_chart.series_colors = vec![DEFAULT_CHART_SERIES_COLOR.into()];

    line_chart.legend_font_size = DEFAULT_CHART_TEXT_SIZE;
    line_chart.legend_font_color = DEFAULT_CHART_TEXT_COLOR.into();
    line_chart.legend_align = Align::Left;

    line_chart.grid_stroke_color = DEFAULT_CHART_GRID_STROKE_COLOR.into();
    line_chart.grid_stroke_width = 1.0;

    line_chart.x_axis_font_size = DEFAULT_CHART_TEXT_SIZE;
    line_chart.x_axis_stroke_color = DEFAULT_CHART_X_AXIS_STROKE_COLOR.into();
    line_chart.x_axis_font_color = DEFAULT_CHART_TEXT_COLOR.into();
    line_chart.x_axis_name_gap = 2.0;
    line_chart.x_axis_height = 18.0;

    line_chart.y_axis_configs[0].axis_font_size = DEFAULT_CHART_TEXT_SIZE;
    line_chart.y_axis_configs[0].axis_font_color = DEFAULT_CHART_TEXT_COLOR.into();
    line_chart.y_axis_configs[0].axis_stroke_color = Color::transparent();
    line_chart.y_axis_configs[0].axis_name_gap = 6.0;
    line_chart.y_axis_configs[0].axis_split_number = 5;
    line_chart.y_axis_configs[0].axis_width = Some(58.0);

    line_chart
}

pub fn make_celsius_line_chart(series: Vec<Series>, x_axis_data: Vec<String>) -> LineChart {
    let mut line_chart = LineChart::new(series, x_axis_data);

    line_chart.series_list[0].y_axis_index = 1;
    line_chart.y_axis_configs[0].axis_formatter = Some("{c} °C".to_string());

    line_chart
}

pub fn make_percent_line_chart(series: Vec<Series>, x_axis_data: Vec<String>) -> LineChart {
    let mut line_chart = LineChart::new(series, x_axis_data);

    line_chart.series_list[0].y_axis_index = 1;
    line_chart.y_axis_configs[0].axis_formatter = Some("{c} %".to_string());
    line_chart.y_axis_configs[0].axis_min = Some(0.0);
    line_chart.y_axis_configs[0].axis_min = Some(100.0);

    line_chart
}

pub fn make_lux_line_chart(series: Vec<Series>, x_axis_data: Vec<String>) -> LineChart {
    let mut line_chart = LineChart::new(series, x_axis_data);

    line_chart.series_list[0].y_axis_index = 1;
    line_chart.y_axis_configs[0].axis_formatter = Some("{c} lx".to_string());

    line_chart
}
