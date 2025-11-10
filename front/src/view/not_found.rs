use sycamore::component::Props;
use sycamore::prelude::*;

use crate::component::layout::centered::discover::DiscoverCenteredLayoutComponent;
use crate::component::button::big_accentuation::BigAccentuationButtonComponentProperties;

#[component]
pub fn NotFoundView<G: Html>() -> View<G> {
    let discover_button_properties = <BigAccentuationButtonComponentProperties<G> as Props>
        ::builder()
        .text(*create_signal("Retour à l'accueil".to_string()))
        .link_path(*create_signal("/".to_string()))
        .build();

    // prettier-ignore
    view! {
        DiscoverCenteredLayoutComponent(
            title=*create_signal("Pas non trouvée".to_string()),
            discover_button_properties=discover_button_properties
        )
    }
}
