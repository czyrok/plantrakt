use sycamore::prelude::*;

use super::super::super::button::big_accentuation::{
    BigAccentuationButtonComponent,
    BigAccentuationButtonComponentProperties,
};
use crate::component::{
    header::HeaderComponentConnexionButtonType,
    layout::default::DefaultLayoutComponent,
};

#[derive(Props)]
pub struct DiscoverCenteredLayoutComponentProperties<G: Html> {
    title: ReadSignal<String>,
    discover_button_properties: BigAccentuationButtonComponentProperties<G>,
}

#[component]
pub fn DiscoverCenteredLayoutComponent<G: Html>(
    properties: DiscoverCenteredLayoutComponentProperties<G>
) -> View<G> {
    let instantiated_discover_button: View<G> = BigAccentuationButtonComponent(
        properties.discover_button_properties
    );

    // prettier-ignore
    view! {
        DefaultLayoutComponent(
            use_header_content_gap=*create_signal(false),
            header_connexion_button_type=*create_signal(HeaderComponentConnexionButtonType::Login),
        ) {
            div(class="flex flex-col gap-page-content-gap items-center justify-center self-stretch flex-1 relative overflow-hidden") {
                h1(class="text-page-title text-left font-title-medium-font-family text-title-medium-font-size leading-title-medium-line-height font-title-medium-font-weight relative") {
                    (properties.title.get_clone())
                }

                (instantiated_discover_button)
            }
        }
    }
}
