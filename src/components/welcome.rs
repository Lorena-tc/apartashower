use leptos::*;

#[component]
pub fn Welcome(on_enter: Callback<()>) -> impl IntoView {
    view! {
        <div class="welcome-container">
            <div class="welcome-card">
                <div class="welcome-icon">{"💐"}</div>
                <h1 class="welcome-titulo">{"¡Están invitados!"}</h1>
                <p class="welcome-nota">
                    {"✨ Estamos por celebrar un momento muy especial! Con mucha alegria queremos compartir y disfrutar junto a nuestros familiares y amigos la llegada de una nueva etapa: la construccion de nuestro hogar. Nos hace muy felices contar con la presencia de cada uno de ustedes en este dia que sera, sin duda, un recuerdo inolvidable. Si desean acompañarnos con un detalle, hemos preparado una lista de sugerencias para que puedan elegir la opcion que mas deseen. Tambien pueden escribir otra alternativa si asi lo desean. Esta seleccion sera totalmente anonima, con el fin de ayudarnos en evitar repeticiones. Lo mas importante para nosotros es poder compartir este momento rodeados de las personas que queremos. Gracias por ser parte de este nuevo comienzo. ✨"}
                </p>
                <div class="welcome-flores">{"🌸 🌷 🌸"}</div>
                <button
                    class="btn-entrar"
                    on:click=move |_| on_enter.call(())
                >
                    {"Ver lista de regalos"}
                </button>
            </div>
        </div>
    }
}
