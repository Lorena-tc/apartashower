mod models;
mod firebase;
mod components;

use leptos::*;
use components::gift_list::GiftList;
use components::thank_you::ThankYou;
use components::welcome::Welcome;

#[component]
fn App() -> impl IntoView {
    let (screen, set_screen) = create_signal("welcome");

    view! {
        <div>
            {move || match screen.get() {
                "welcome" => view! {
                    <Welcome on_enter=Callback::new(move |_| set_screen.set("gifts")) />
                }.into_view(),
                "gifts" => view! {
                    <GiftList on_exit=Callback::new(move |_| set_screen.set("thanks")) />
                }.into_view(),
                _ => view! {
                    <ThankYou />
                }.into_view(),
            }}
        </div>
    }
}

fn main() {
    mount_to_body(|| view! { <App /> })
}
