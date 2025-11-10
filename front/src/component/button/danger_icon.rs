use sycamore::prelude::*;

use crate::component::icon::button::{ ButtonIconComponent, ButtonIconComponentType };

#[derive(Props)]
pub struct DangerIconButtonComponentProperties<G: Html> {
    button_icon_type: ButtonIconComponentType,
    #[prop(default)]
    on_click_thread: Option<Signal<()>>,
    attributes: Attributes<G>,
}

#[component]
pub fn DangerIconButtonComponent<G: Html>(
    properties: DangerIconButtonComponentProperties<G>
) -> View<G> {
    // prettier-ignore
    view! {
        button(
            class="bg-button-red-background hover:bg-button-red-background-hover-click rounded-button-primary-icon-red-icon-border-radius border-solid border-button-red-border focus:border-button-red-border-click border-2 p-button-primary-icon-red-icon-padding flex flex-row gap-0 items-start justify-start shrink-0 relative overflow-hidden",
            on:click=move |_| {
                if let Some(on_click_thread) = properties.on_click_thread {
                    on_click_thread.set(());
                }
            },
            ..properties.attributes
        ) {
            ButtonIconComponent(button_icon_type=properties.button_icon_type)
        }
    }
}
