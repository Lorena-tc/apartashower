use leptos::*;

#[component]
pub fn ThankYou() -> impl IntoView {
    view! {
        <div class="thankyou-container">
            <div class="thankyou-card">
                <div class="thankyou-icon">{"💍"}</div>
                <h1 class="thankyou-titulo">{"Muchas gracias!"}</h1>
                <p class="thankyou-nota">
                    {"Queremos expresar nuestro más sincero agradecimiento a cada una de las personas que hoy nos acompañan en este momento tan especial. Para nosotros significa muchísimo contar con su presencia, su cariño, sus buenos deseos y cada muestra de amor que han tenido hacia nosotros mientras nos preparamos para comenzar esta nueva etapa como familia. Más allá de cualquier detalle o regalo, valoramos profundamente el tiempo que han dedicado para compartir con nosotros esta celebración. Nos sentimos inmensamente bendecidos de estar rodeados de personas tan valiosas, que han sido parte de nuestra historia y que hoy nos acompañan en la construcción de este sueño. Gracias por celebrar nuestra alegría, por apoyarnos en este camino y por hacer que este día sea aún más especial e inolvidable para ambos. Que Dios les bendiga y continúe llenando sus hogares de Su amor, Su paz, Su gracia, salud y unión ❤️✨"}
                </p>
                <div class="thankyou-flores">{"🌸 🌷 🌸"}</div>
            </div>
        </div>
    }
}
