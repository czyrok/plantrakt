use sycamore::prelude::*;
use super::super::icon::input::{ InputIconComponent, InputIconComponentType };

#[derive(Props)]
pub struct TextInputFormComponentProperties<G: Html> {
    input_icon_type: InputIconComponentType,
    attributes: Attributes<G>,
}

#[component]
pub fn TextInputFormComponent<G: Html>(properties: TextInputFormComponentProperties<G>) -> View<G> {
    // prettier-ignore
    view! {
        label(class="bg-text-input-background has-[:focus]:bg-text-input-background-focus rounded-text-input-border-radius border-solid border-text-input-border border-2 pt-text-input-vertical-padding pr-text-input-horizontal-padding pb-text-input-vertical-padding pl-text-input-horizontal-padding flex flex-row items-center justify-between shrink-0 w-text-input-width relative overflow-hidden") {
            input(
                class="appearance-none bg-transparent outline-none placeholder:opacity-text-input-placeholder placeholder:text-text-input-text placeholder:text-left placeholder:font-text-input-text-font-family placeholder:text-text-input-text-font-size placeholder:leading-text-input-text-line-height placeholder:font-text-input-text-font-weight text-text-input-text text-left font-text-input-text-font-family text-text-input-text-font-size leading-text-input-text-line-height font-text-input-text-font-weight relative flex-1",
                ..properties.attributes
            )

            InputIconComponent(input_icon_type=properties.input_icon_type)
        }
    }
}
