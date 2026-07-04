use leptos::*;
use crate::models::Gift;

#[component]
pub fn GiftCard(
    gift: Gift,
    on_select: Callback<String>,
    selected_by_me: bool,
) -> impl IntoView {
    let is_taken = gift.taken;
    let gift_id = gift.id.clone();
    let name = gift.name.clone();
    let color = gift.color.clone();

    let card_style = format!(
        "background-color: {}; border-radius: 1.5rem; padding: 1.8rem 1.2rem; text-align: center; box-shadow: 0 4px 20px rgba(180,150,140,0.15); border: 1px solid rgba(255,255,255,0.5); opacity: {};",
        color,
        if is_taken { "0.5" } else { "1" }
    );

    view! {
        <div style={card_style}>
            <p style="font-size: 1rem; color: #4a3f3a; margin-bottom: 1rem; font-weight: 600; line-height: 1.4;">
                {name}
            </p>
            {if is_taken {
                view! {
                    <div>
                        <span style="font-size: 1.4rem; color: #888; display: block; margin-bottom: 0.4rem;">{"✓"}</span>
                        <p style="font-size: 0.78rem; color: #888;">{"No disponible"}</p>
                    </div>
                }.into_view()
            } else if selected_by_me {
                view! {
                    <div>
                        <span style="font-size: 1.4rem; color: #c4a0a8; display: block; margin-bottom: 0.4rem;">{"✓"}</span>
                        <p style="font-size: 0.78rem; color: #c4a0a8;">{"Seleccionado por ti"}</p>
                    </div>
                }.into_view()
            } else {
                view! {
                    <div>
                        <button
                            style="background: rgba(255,255,255,0.8); border: none; border-radius: 2rem; padding: 0.5rem 1.4rem; font-size: 0.85rem; color: #4a3f3a; cursor: pointer; margin-bottom: 0.4rem; box-shadow: 0 2px 8px rgba(0,0,0,0.1); font-weight: 500;"
                            on:click=move |_| on_select.call(gift_id.clone())
                        >
                            {"Escoger"}
                        </button>
                        <p style="font-size: 0.78rem; color: #5a7a5a;">{"Disponible"}</p>
                    </div>
                }.into_view()
            }}
        </div>
    }
}
