use sycamore::prelude::*;
use crate::component::alert::AlertComponent;
use crate::component::background::BackgroundComponent;
use crate::component::header::{ HeaderComponent, HeaderComponentConnexionButtonType };

#[derive(Props)]
pub struct DefaultLayoutComponentProperties<G: Html> {
    use_header_content_gap: ReadSignal<bool>,
    #[prop(default)]
    header_connexion_button_type: ReadSignal<HeaderComponentConnexionButtonType>,
    #[prop(default)]
    error_message_thread: ReadSignal<String>,
    children: Children<G>,
}

#[component]
pub fn DefaultLayoutComponent<G: Html>(properties: DefaultLayoutComponentProperties<G>) -> View<G> {
    let instantiated_content = *create_signal(properties.children.call());

    // prettier-ignore
    view! {
        (if properties.use_header_content_gap.get_clone() {
            view! {
                div(class="min-h-screen bg-page-background flex flex-col gap-page-gap items-start justify-start shrink-0 relative overflow-hidden") {
                    BackgroundComponent
        
                    HeaderComponent(connexion_button_type=properties.header_connexion_button_type)
        
                    (instantiated_content.get_clone())
                }
            }
        } else {
            view! {
                div(class="min-h-screen bg-page-background flex flex-col gap-0 items-start justify-start shrink-0 relative overflow-hidden") {
                    BackgroundComponent
        
                    HeaderComponent(connexion_button_type=properties.header_connexion_button_type)
        
                    (instantiated_content.get_clone())
                }
            }
        })

        AlertComponent(error_message_thread=properties.error_message_thread)
    }
}
