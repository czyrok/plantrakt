use sycamore::prelude::*;

#[derive(Props)]
pub struct PrimaryButtonComponentProperties<G: Html> {
    text: ReadSignal<String>,
    link_path: Option<ReadSignal<String>>,
    attributes: Attributes<G>,
}

#[component]
pub fn PrimaryButtonComponent<G: Html>(properties: PrimaryButtonComponentProperties<G>) -> View<G> {
    // prettier-ignore
    view! {
        (if let Some(link_path) = properties.link_path.clone() {
            view! {
                a(
                    class="group bg-button-primary-background enabled:hover:bg-button-primary-background-hover-click rounded-button-primary-accentuation-border-radius border-solid border-button-primary-border focus:border-button-primary-border-click border-2 pt-button-primary-accentuation-vertical-padding pr-button-primary-accentuation-horizontal-padding pb-button-primary-accentuation-vertical-padding pl-button-primary-accentuation-horizontal-padding flex flex-row gap-0 items-start justify-start shrink-0 relative overflow-hidden",
                    href=(link_path)
                ) {
                    span(class="group-[:disabled]:opacity-button-primary-text-disabled text-button-text text-left font-button-primary-font-family text-button-primary-font-size leading-button-primary-line-height font-button-primary-font-weight relative") {
                        (properties.text.get_clone())
                    }
                }
            }
        } else {
            view! {
                button(
                    class="group bg-button-primary-background enabled:hover:bg-button-primary-background-hover-click rounded-button-primary-accentuation-border-radius border-solid border-button-primary-border focus:border-button-primary-border-click border-2 pt-button-primary-accentuation-vertical-padding pr-button-primary-accentuation-horizontal-padding pb-button-primary-accentuation-vertical-padding pl-button-primary-accentuation-horizontal-padding flex flex-row gap-0 items-start justify-start shrink-0 relative overflow-hidden",
                    ..properties.attributes
                ) {
                    span(class="group-[:disabled]:opacity-button-primary-text-disabled text-button-text text-left font-button-primary-font-family text-button-primary-font-size leading-button-primary-line-height font-button-primary-font-weight relative") {
                        (properties.text.get_clone())
                    }
                }
            }
        })
    }
}
