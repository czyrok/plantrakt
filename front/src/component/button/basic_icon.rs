use sycamore::prelude::*;

use crate::component::icon::button::{ ButtonIconComponent, ButtonIconComponentType };

#[derive(Props)]
pub struct BasicIconButtonComponentProperties<G: Html> {
    button_icon_type: ButtonIconComponentType,
    attributes: Attributes<G>,
}

#[component]
pub fn BasicIconButtonComponent<G: Html>(
    properties: BasicIconButtonComponentProperties<G>
) -> View<G> {
    // prettier-ignore
    view! {
        button(
            class="bg-button-primary-background hover:bg-button-primary-background-hover-click rounded-button-primary-icon-red-icon-border-radius border-solid border-button-primary-border focus:border-button-primary-border-click border-2 p-button-primary-icon-red-icon-padding flex flex-row gap-0 items-start justify-start shrink-0 relative overflow-hidden",
            ..properties.attributes
        ) {
            ButtonIconComponent(button_icon_type=properties.button_icon_type)
        }
    }
}
