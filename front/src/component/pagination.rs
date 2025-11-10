use sycamore::prelude::*;
use super::button::primary::PrimaryButtonComponent;

#[derive(Props)]
pub struct PaginationComponentProperties {
    #[prop(default)]
    current_page_index: Signal<u16>,
    total_page: Signal<u16>,
}

#[component]
pub fn PaginationComponent<G: Html>(properties: PaginationComponentProperties) -> View<G> {
    let current_page_index = properties.current_page_index;
    let total_page = properties.total_page;

    let is_previous_button_disabled = create_memo(move || current_page_index.get() <= 0);
    let is_next_button_disabled = create_memo(
        move || current_page_index.get() >= total_page.get() - 1
    );

    let pagination_text = create_memo(move || {
        let current_page_value = current_page_index.get() + 1;

        let mut pagination_text = current_page_value.to_string();

        pagination_text.push_str("/");
        pagination_text.push_str(total_page.get().to_string().as_mut_str());

        pagination_text
    });

    let decrement_current_page_index = move || {
        if is_previous_button_disabled.get() {
            return;
        }

        current_page_index.set(current_page_index.get() - 1);
    };

    let increment_current_page_index = move || {
        if is_next_button_disabled.get() {
            return;
        }

        current_page_index.set(current_page_index.get() + 1);
    };

    // prettier-ignore
    view! {
        div(class="grid grid-cols-3 items-start w-full relative overflow-hidden") {
            div(class="flex flex-row justify-start") {
                PrimaryButtonComponent(
                    text=*create_signal("Précédent".to_string()),
                    attr:disabled=is_previous_button_disabled.get_clone(),
                    on:click = move |_| decrement_current_page_index()
                )
            }

            div(class="flex flex-row justify-center") {
                PrimaryButtonComponent(text=pagination_text, attr:disabled=true)
            }

            div(class="flex flex-row justify-end") {
                PrimaryButtonComponent(
                    text=*create_signal("Suivant".to_string()),
                    attr:disabled=is_next_button_disabled.get_clone(),
                    on:click = move |_| increment_current_page_index()
                )
            }
        }
    }
}
