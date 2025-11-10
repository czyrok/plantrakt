use sycamore::prelude::*;

#[derive(Props)]
pub struct DropdownMenuFormComponentProperties<G: Html> {
    select_options: ReadSignal<Vec<(String, String)>>,
    attributes: Attributes<G>,
}

#[component]
pub fn DropdownMenuFormComponent<G: Html>(
    properties: DropdownMenuFormComponentProperties<G>
) -> View<G> {
    // prettier-ignore
    view! {
        label(class="flex flex-row items-center justify-between shrink-0 w-dropdown-menu-width relative overflow-hidden") {
            select(
                class="appearance-none outline-none bg-dropdown-menu-background hover:bg-dropdown-menu-background-hover-click rounded-dropdown-menu-border-radius border-solid border-dropdown-menu-border has-[:focus]:border-dropdown-menu-border-click border-2 w-full pt-dropdown-menu-vertical-padding pr-dropdown-menu-horizontal-padding pb-dropdown-menu-vertical-padding pl-dropdown-menu-horizontal-padding text-dropdown-menu-text text-left font-dropdown-menu-text-font-family text-dropdown-menu-text-font-size leading-dropdown-menu-text-line-height font-dropdown-menu-text-font-weight relative",
                ..properties.attributes
            ) {
                Indexed(
                    iterable=properties.select_options,
                    view=|select_option| view! {
                        option(value=select_option.0) {
                            (select_option.1)
                        }
                    },
                )
            }

            span(class="pointer-events-none absolute right-dropdown-menu-horizontal-padding text-dropdown-menu-icon shrink-0 w-dropdown-menu-icon-size h-dropdown-menu-icon-size overflow-hidden") {
                svg(xmlns="http://www.w3.org/2000/svg", width="100%", height="100%", fill="none", viewBox="0 0 25 25") {
                    path(stroke="currentColor", stroke-linecap="round", stroke-linejoin="round", stroke-width="1.5", d="M12.5 16.016 5.469 8.984m14.062 0L12.5 16.016")
                }
            }
        }
    }
}
