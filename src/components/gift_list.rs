use leptos::*;
use crate::models::Gift;
use crate::firebase::{get_gifts, take_gift, save_custom_gift, get_custom_gifts};
use crate::components::gift_card::GiftCard;

#[component]
pub fn GiftList(on_exit: Callback<()>) -> impl IntoView {
    let (gifts, set_gifts) = create_signal(vec![]);
    let (my_selections, set_my_selections) = create_signal(vec![]);
    let (confirmed, set_confirmed) = create_signal(false);
    let (custom_gift, set_custom_gift) = create_signal(String::new());
    let (custom_sent, set_custom_sent) = create_signal(false);
    let (custom_list, set_custom_list) = create_signal(vec![]);

    create_effect(move |_| {
        spawn_local(async move {
            let loaded = get_gifts().await;
            set_gifts.set(loaded);
            let customs = get_custom_gifts().await;
            set_custom_list.set(customs);
        });
    });

    let handle_select = Callback::new(move |gift_id: String| {
        set_my_selections.update(|list| {
            if !list.contains(&gift_id) {
                list.push(gift_id);
            }
        });
    });

    let handle_confirm = Callback::new(move |_: ()| {
        let selections = my_selections.get();
        spawn_local(async move {
            for id in selections {
                take_gift(&id).await;
            }
        });
        set_confirmed.set(true);
    });

    let handle_custom = Callback::new(move |_: ()| {
        let text = custom_gift.get();
        if !text.trim().is_empty() {
            let text2 = text.clone();
            spawn_local(async move {
                save_custom_gift(&text2).await;
            });
            set_custom_list.update(|list| list.push(text));
            set_custom_sent.set(true);
        }
    });

    view! {
        <div class="container">
            <div class="header">
                <h1 class="titulo">{"Lista de Regalos"}</h1>
                <p class="subtitulo">{"Escoge uno o varios regalos. Cada regalo es unico!"}</p>
            </div>
            <div class="nota-colores">
                <p><strong>{"Tabla de colores: "}</strong>
                {"Sugerimos regalos en colores tierra, blanco o negro."}
                </p>
            </div>
            <div class="gifts-grid">
                <For
                    each=move || gifts.get()
                    key=|gift| gift.id.clone()
                    children=move |gift: Gift| {
                        let id = gift.id.clone();
                        let is_mine = my_selections.get().contains(&id);
                        view! {
                            <GiftCard
                                gift=gift
                                on_select=handle_select
                                selected_by_me=is_mine
                            />
                        }
                    }
                />
            </div>

            {move || {
                let list = custom_list.get();
                if !list.is_empty() {
                    view! {
                        <div style="margin-bottom:2rem;">
                            <h2 style="font-family:'Cormorant Garamond',serif;font-size:1.8rem;font-weight:300;color:#4a3f3a;text-align:center;margin-bottom:1.5rem;">
                                {"Regalos personalizados"}
                            </h2>
                            <div class="gifts-grid">
                                <For
                                    each=move || custom_list.get()
                                    key=|name| name.clone()
                                    children=move |name: String| {
                                        view! {
                                            <div style="background-color:#e8e0f0;border-radius:1.5rem;padding:1.8rem 1.2rem;text-align:center;box-shadow:0 4px 20px rgba(180,150,140,0.15);opacity:0.6;">
                                                <p style="font-size:1rem;color:#3a2a2a;margin-bottom:0.8rem;font-weight:600;text-decoration:line-through;">
                                                    {name}
                                                </p>
                                                <span style="font-size:1.4rem;color:#b0a8a0;display:block;margin-bottom:0.4rem;">{"✓"}</span>
                                                <p style="font-size:0.78rem;color:#b0a8a0;">{"Ya escogido"}</p>
                                            </div>
                                        }
                                    }
                                />
                            </div>
                        </div>
                    }.into_view()
                } else {
                    view! { <span></span> }.into_view()
                }
            }}

            <div style="background:white;border-radius:1.5rem;padding:2rem;margin-bottom:2rem;box-shadow:0 4px 20px rgba(180,150,140,0.15);border:1px solid #f0e8e0;text-align:center;">
                <p style="font-size:1.4rem;color:#4a3f3a;margin-bottom:0.5rem;">
                    {"Quieres regalar algo diferente?"}
                </p>
                <p style="font-size:0.9rem;color:#b0a8a0;margin-bottom:1.2rem;">
                    {"Escribe aqui tu idea de regalo"}
                </p>
                {move || if custom_sent.get() {
                    view! {
                        <p style="color:#a0c4a8;font-size:1rem;">{"Gracias! Tu regalo fue registrado"}</p>
                    }.into_view()
                } else {
                    view! {
                        <div>
                            <input
                                type="text"
                                placeholder="Ej: Juego de sabanas..."
                                style="width:80%;padding:0.8rem 1.2rem;border:1px solid #f0e8e0;border-radius:2rem;font-size:0.95rem;color:#4a3f3a;outline:none;margin-bottom:1rem;"
                                on:input=move |e| {
                                    use wasm_bindgen::JsCast;
                                    let val = e.target().unwrap().unchecked_into::<web_sys::HtmlInputElement>().value();
                                    set_custom_gift.set(val);
                                }
                            />
                            <br/>
                            <button
                                style="background:linear-gradient(135deg,#f4c6d0,#d8ccf0);border:none;border-radius:3rem;padding:0.7rem 2rem;font-size:0.95rem;color:#4a3f3a;cursor:pointer;"
                                on:click=move |_| handle_custom.call(())
                            >
                                {"Enviar regalo"}
                            </button>
                        </div>
                    }.into_view()
                }}
            </div>

            <div class="acciones">
                {move || if !confirmed.get() && !my_selections.get().is_empty() {
                    view! {
                        <button class="btn-confirmar" on:click=move |_| handle_confirm.call(())>
                            {"Confirmar seleccion"}
                        </button>
                    }.into_view()
                } else {
                    view! { <span></span> }.into_view()
                }}
                <button class="btn-salir" on:click=move |_| on_exit.call(())>
                    {"Salir"}
                </button>
            </div>
        </div>
    }
}
