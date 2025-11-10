use sycamore::prelude::*;

use super::super::super::button::accentuation::{
    AccentuationButtonComponent,
    AccentuationButtonComponentProperties,
};
use super::super::super::link::basic::{ BasicLinkComponent, BasicLinkComponentProperties };
use crate::component::header::HeaderComponentConnexionButtonType;
use crate::component::layout::default::DefaultLayoutComponent;

#[derive(Props)]
pub struct FormCenteredLayoutComponentProperties<G: Html> {
    title: ReadSignal<String>,
    cancel_link_properties: BasicLinkComponentProperties,
    validate_button_properties: AccentuationButtonComponentProperties<G>,
    #[prop(default)]
    header_connexion_button_type: ReadSignal<HeaderComponentConnexionButtonType>,
    error_message_thread: ReadSignal<String>,
    children: Children<G>,
}

#[component]
pub fn FormCenteredLayoutComponent<G: Html>(
    properties: FormCenteredLayoutComponentProperties<G>
) -> View<G> {
    let instantiated_form_fields: View<G> = properties.children.call();

    let instantiated_cancel_link: View<G> = BasicLinkComponent(properties.cancel_link_properties);
    let instantiated_validate_button: View<G> = AccentuationButtonComponent(
        properties.validate_button_properties
    );

    // prettier-ignore
    view! {
        DefaultLayoutComponent(
            use_header_content_gap=*create_signal(false),
            header_connexion_button_type=properties.header_connexion_button_type,
            error_message_thread=properties.error_message_thread
        ) {
            div(class="flex flex-col gap-page-content-gap items-center justify-center self-stretch flex-1 relative overflow-hidden") {
                h1(class="text-page-title text-left font-title-regular-font-family text-title-regular-font-size leading-title-regular-line-height font-title-regular-font-weight relative") {
                    (properties.title.get_clone())
                }

                div(class="flex flex-col gap-form-fields-gap items-center justify-start shrink-0 relative") {
                    (instantiated_form_fields)
                }

                div(class="flex flex-row gap-form-actions-gap items-center justify-center self-stretch shrink-0 relative") {
                    (instantiated_cancel_link)
                    (instantiated_validate_button)
                }
            }
        }
    }
}
