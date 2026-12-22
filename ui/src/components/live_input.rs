use std::collections::{BTreeSet, HashSet};

use leptos::prelude::*;
use sf6_core::input::direction::{SocdMode, numpad_with_socd};
use sf6_core::input::layout::Layout;
use sf6_core::input::types::{Button, Control, Dir};

use crate::components::input_string::InputString;

/// As oito direções e o neutro, na ordem em que aparecem na tela (de cima para baixo).
const GATE: [u8; 9] = [7, 8, 9, 4, 5, 6, 1, 2, 3];

/// Painel de fliperama ao vivo: a alavanca e os botões do jogo acendem enquanto estão apertados.
/// A direção é a da tela, sem inverter pelo lado. Serve para conferir a calibração num olhar.
#[component]
pub fn LiveInput(held: RwSignal<BTreeSet<Control>>, socd: RwSignal<SocdMode>, layout: Layout) -> impl IntoView {
    let dir = Memo::new(move |_| {
        let dirs: HashSet<Dir> = held.with(|h| h.iter().filter_map(|c| c.dir()).collect());
        numpad_with_socd(&dirs, true, socd.get())
    });
    let on = move |b: Button| held.with(|h| h.iter().any(|c| layout.presses(*c).contains(&b)));
    view! {
        <div class="panel" role="img" aria-label="Alavanca e botões apertados agora" data-testid="live" data-dir=move || dir.get().to_string()>
            <div class="panel__gate">
                {GATE
                    .iter()
                    .map(|&d| {
                        view! {
                            <span class="panel__dir" class:panel__dir--on=move || dir.get() == d>
                                {(d != 5).then(|| view! { <InputString input=d.to_string() /> })}
                            </span>
                        }
                    })
                    .collect_view()}
            </div>
            <div class="panel__buttons" class:panel__buttons--four=layout == Layout::Tekken>
                {layout
                    .buttons()
                    .iter()
                    .map(|&b| {
                        let punch = matches!(b, Button::LP | Button::MP | Button::HP);
                        view! {
                            <span
                                class=format!("panel__btn panel__btn--{}", if punch { "punch" } else { "kick" })
                                class:panel__btn--on=move || on(b)
                                data-button=layout.button(b)
                            >
                                {layout.button(b)}
                            </span>
                        }
                    })
                    .collect_view()}
            </div>
        </div>
    }
}
