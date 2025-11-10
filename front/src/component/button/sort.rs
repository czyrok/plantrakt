use sycamore::prelude::*;
use super::super::icon::button::{ ButtonIconComponent, ButtonIconComponentType };

#[derive(Props)]
pub struct SortButtonComponentProperties<G: Html> {
    button_icon_type: ButtonIconComponentType,
    attributes: Attributes<G>,
}

#[component]
pub fn SortButtonComponent<G: Html>(properties: SortButtonComponentProperties<G>) -> View<G> {
    // prettier-ignore
    view! {
        button(
            class="[&>*]:hover:text-button-sort-icon-hover [&>*]:focus:text-button-sort-icon-click flex flex-row gap-0 items-start justify-start shrink-0 relative overflow-hidden",
            ..properties.attributes
        ) {
            ButtonIconComponent(button_icon_type=properties.button_icon_type)
        }
    }
}
