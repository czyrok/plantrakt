use sycamore::prelude::*;

#[derive(Props)]
pub struct BigAccentuationButtonComponentProperties<G: Html> {
    text: ReadSignal<String>,
    #[prop(default)]
    link_path: Option<ReadSignal<String>>,
    attributes: Attributes<G>,
}

#[component]
pub fn BigAccentuationButtonComponent<G: Html>(
    properties: BigAccentuationButtonComponentProperties<G>
) -> View<G> {
    // prettier-ignore
    view! {
        (if let Some(link_path) = properties.link_path.clone() {
            view! {
                a (
                    class="bg-button-accentuation-background hover:bg-button-accentuation-background-hover-click rounded-button-primary-accentuation-border-radius border-solid border-button-accentuation-border focus:border-button-accentuation-border-click border-[3px] pt-button-primary-accentuation-vertical-padding pr-button-primary-accentuation-horizontal-padding pb-button-primary-accentuation-vertical-padding pl-button-primary-accentuation-horizontal-padding flex flex-row gap-0 items-start justify-start shrink-0 relative overflow-hidden",
                    href=(link_path)
                ) {
                    span(class="text-button-text text-left font-button-accentuation-big-font-family text-button-accentuation-big-font-size leading-button-accentuation-big-line-height font-button-accentuation-big-font-weight relative") {
                        (properties.text.get_clone())
                    }
                }
            }
        } else {
            view! {
                button (
                    class="bg-button-accentuation-background hover:bg-button-accentuation-background-hover-click rounded-button-primary-accentuation-border-radius border-solid border-button-accentuation-border focus:border-button-accentuation-border-click border-[3px] pt-button-primary-accentuation-vertical-padding pr-button-primary-accentuation-horizontal-padding pb-button-primary-accentuation-vertical-padding pl-button-primary-accentuation-horizontal-padding flex flex-row gap-0 items-start justify-start shrink-0 relative overflow-hidden",
                    ..properties.attributes
                ) {
                    span(class="text-button-text text-left font-button-accentuation-big-font-family text-button-accentuation-big-font-size leading-button-accentuation-big-line-height font-button-accentuation-big-font-weight relative") {
                        (properties.text.get_clone())
                    }
                }
            }
        })
    }
}
