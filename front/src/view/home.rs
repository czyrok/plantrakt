use sycamore::component::Props;
use sycamore::prelude::*;

use crate::component::layout::centered::discover::DiscoverCenteredLayoutComponent;
use crate::component::button::big_accentuation::BigAccentuationButtonComponentProperties;

#[component]
pub fn HomeView<G: Html>() -> View<G> {
    let discover_button_properties = <BigAccentuationButtonComponentProperties<G> as Props>
        ::builder()
        .text(*create_signal("Commencer".to_string()))
        .link_path(*create_signal("/login".to_string()))
        .build();

    // prettier-ignore
    view! {
        DiscoverCenteredLayoutComponent(
            title=*create_signal("Plantrakt".to_string()),
            discover_button_properties=discover_button_properties
        )
    }
}
