use sycamore::prelude::*;

#[derive(Props)]
pub struct AlertComponentProperties {
    error_message_thread: ReadSignal<String>,
}

#[component]
pub fn AlertComponent<G: Html>(properties: AlertComponentProperties) -> View<G> {
    let has_error = create_memo(
        move || properties.error_message_thread.get_clone().is_empty() == false
    );

    // prettier-ignore
    view! {
        (if has_error.get_clone() {
            view! {
                div(class="fixed top-0 left-1/2 transform -translate-x-1/2 bg-alert-background rounded-alert-border-radius border-solid border-alert-border border-2 pt-alert-vertical-padding pr-alert-horizontal-padding pb-alert-vertical-padding pl-alert-horizontal-padding flex flex-row gap-0 items-center justify-center overflow-hidden") {
                    span(class="text-alert-text text-left font-text-regular-font-family text-text-regular-font-size leading-text-regular-line-height font-text-regular-font-weight relative") {
                        (properties.error_message_thread.get_clone())
                    }
                }
            }
        } else {
            view! { }
        })
    }
}
