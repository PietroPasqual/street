//! Calibração: quais teclas e botões valem no Treino, o monitor do que chega e o "Desfazer" de cada troca.
use std::time::Duration;

use leptos::prelude::*;
use sf6_core::input::bindings::{
    Binding, Bindings, binding_label, binding_owners, default_bindings_for, save_bindings, set_binding,
};
use sf6_core::input::deadzone::{
    DEADZONE_KEY, DEADZONE_MAX, DEADZONE_MIN, DEADZONE_STEP, DRIFT_MS, Drift, DriftTest, clamp_deadzone, load_deadzone,
    percent, save_deadzone,
};
use sf6_core::input::direction::SocdMode;
use sf6_core::input::layout::Layout;
use sf6_core::input::types::Control;

use super::state::control_label;
use crate::components::compact_button::CompactLook;
use crate::components::slider::Slider;
use crate::input::Sticks;
use crate::state::saved_keys;
use crate::storage;

/// Quanto tempo o aviso da calibração (com o "Desfazer") fica na tela.
const NOTICE_MS: u64 = 10_000;
/// Antes de medir o drift, o tempo de a leitura sem zona morta chegar.
const DRIFT_WARMUP_MS: u64 = 500;

/// Aviso da calibração, com as ligações de antes para o "Desfazer".
#[derive(Clone)]
struct Notice {
    id: u32,
    text: String,
    undo: Bindings,
}

/// As ligações de agora e a troca em andamento.
#[derive(Clone, Copy)]
pub struct Calibration {
    /// Cada jogo tem a sua calibração.
    layout: Layout,
    pub bindings: RwSignal<Bindings>,
    /// A cópia que o resto do app lê.
    keys: RwSignal<Bindings>,
    /// O controle que espera uma tecla ou um botão.
    pub waiting: RwSignal<Option<Control>>,
    pub sticks: Sticks,
    notice: RwSignal<Option<Notice>>,
    seq: StoredValue<u32>,
}

impl Calibration {
    pub fn load(layout: Layout, keys: RwSignal<Bindings>) -> Self {
        Calibration {
            layout,
            keys,
            bindings: RwSignal::new(saved_keys(layout)),
            waiting: RwSignal::new(None),
            sticks: Sticks {
                zone: RwSignal::new(load_deadzone(storage::get(DEADZONE_KEY).as_deref())),
                testing: RwSignal::new(false),
                drift: StoredValue::new(None),
            },
            notice: RwSignal::new(None),
            seq: StoredValue::new(0),
        }
    }

    /// "Baixo e Cima": nomes dos controles numa frase.
    fn names(self, list: &[Control]) -> String {
        list.iter().map(|c| control_label(self.layout, *c)).collect::<Vec<_>>().join(" e ")
    }

    fn save(self, b: &Bindings) {
        storage::set(self.layout.bindings_key(), &save_bindings(b));
        self.keys.set(b.clone());
    }

    fn notify(self, text: String, undo: Bindings) {
        let Self { notice, seq, .. } = self;
        let id = seq.get_value() + 1;
        seq.set_value(id);
        notice.set(Some(Notice { id, text, undo }));
        set_timeout(
            move || {
                // a pessoa pode ter saído do Treino antes de o aviso vencer
                if notice.try_with_untracked(|n| n.as_ref().map(|n| n.id)).flatten() == Some(id) {
                    let _ = notice.try_set(None);
                }
            },
            Duration::from_millis(NOTICE_MS),
        );
    }

    fn undo(self) {
        if let Some(n) = self.notice.get_untracked() {
            self.save(&n.undo);
            self.bindings.set(n.undo);
            self.notice.set(None);
        }
    }

    fn restore(self) {
        let d = default_bindings_for(self.layout);
        let prev = self.bindings.get_untracked();
        self.save(&d);
        self.bindings.set(d.clone());
        if prev != d {
            self.notify("Teclas e botões voltaram ao padrão.".to_owned(), prev);
        }
    }

    /// Chegou a tecla ou o botão que a calibração esperava; `None` quando a pessoa desistiu.
    pub fn capture(self, b: Option<Binding>) {
        let Self { layout, bindings, waiting, .. } = self;
        if let (Some(b), Some(c)) = (b, waiting.get_untracked()) {
            let prev = bindings.get_untracked();
            // a tecla (ou o botão) sai de quem a usava: avisa em vez de trocar calado
            let owners = binding_owners(&prev, &b, c);
            bindings.update(|p| *p = set_binding(p, c, b.clone()));
            bindings.with_untracked(|b| self.save(b));
            if !owners.is_empty() {
                let key = matches!(b, Binding::Key { .. });
                let empty: Vec<Control> = bindings.with_untracked(|now| {
                    owners
                        .iter()
                        .copied()
                        .filter(|&o| !now.get(o).iter().any(|x| matches!(x, Binding::Key { .. }) == key))
                        .collect()
                });
                let mut text = format!(
                    "{} era de {}; agora é de {}.",
                    binding_label(&b),
                    self.names(&owners),
                    control_label(layout, c)
                );
                if !empty.is_empty() {
                    let what = if key { "tecla" } else { "botão de controle" };
                    text.push_str(&format!(" {} ficou sem {what}.", self.names(&empty)));
                }
                self.notify(text, prev);
            }
        }
        waiting.set(None);
    }
}

/// A zona morta da alavanca e o teste que diz se ela se mexe sozinha. Só lê o controle.
#[component]
fn StickPanel(sticks: Sticks, bindings: RwSignal<Bindings>) -> impl IntoView {
    let Sticks { zone, testing, drift } = sticks;
    let result = RwSignal::new(None::<Drift>);
    let pick = move |v: f64| {
        let v = clamp_deadzone(v);
        zone.set(v);
        storage::set(DEADZONE_KEY, &save_deadzone(v));
    };
    // a pessoa pode sair do Treino no meio do teste
    let finish = move || {
        let Some(test) = drift.try_update_value(Option::take) else { return };
        let _ = testing.try_set(false);
        let _ = result.try_set(Some(test.unwrap_or_default().result()));
    };
    let start = move |_| {
        result.set(None);
        testing.set(true);
        set_timeout(
            move || {
                if drift.try_set_value(Some(DriftTest::of(&bindings.get_untracked()))).is_none() {
                    set_timeout(finish, Duration::from_millis(DRIFT_MS));
                }
            },
            Duration::from_millis(DRIFT_WARMUP_MS),
        );
    };
    let hundredths = |v: f64| (v * 100.0).round();
    view! {
        <div class="calibrate__stick">
            <label class="look">
                <span>"Zona morta da alavanca"</span>
                <Slider
                    value=Signal::derive(move || hundredths(zone.get()))
                    min=hundredths(DEADZONE_MIN)
                    max=hundredths(DEADZONE_MAX)
                    step=hundredths(DEADZONE_STEP)
                    disabled=testing
                    on_input=move |v: f64| pick(v / 100.0)
                />
                <output class="look__value">{move || percent(zone.get())}</output>
            </label>
            <p class="calibrate__intro">
                "Quanto a alavanca precisa sair do centro para a direção contar. Mais baixa, responde antes; mais alta, ignora esbarrões e drift."
            </p>
            <button
                type="button"
                class="btn btn--secondary btn--small"
                aria-disabled=move || testing.get().to_string()
                on:click=move |e| if !testing.get_untracked() { start(e) }
            >
                {move || if testing.get() { "Testando..." } else { "Testar o drift" }}
            </button>
            <p class="calibrate__drift" role="status">
                {move || {
                    if testing.get() {
                        "Solte a alavanca e não encoste no controle por 4 segundos.".to_owned()
                    } else {
                        result.get().map(|r| r.words(zone.get())).unwrap_or_default()
                    }
                }}
            </p>
            {move || {
                let better = result.get()?.offer(zone.get())?;
                Some(view! {
                    <button type="button" class="btn btn--secondary btn--small" on:click=move |_| pick(better)>
                        {format!("Usar {}", percent(better))}
                    </button>
                })
            }}
        </div>
    }
}

/// A gaveta "Calibrar teclas e botões".
#[component]
pub fn CalibrationPanel(
    calibration: Calibration,
    /// A última tecla ou botão que chegou, em palavras.
    raw: RwSignal<Option<String>>,
    #[prop(into)] socd: Signal<SocdMode>,
    #[prop(into)] on_socd: Callback<SocdMode>,
) -> impl IntoView {
    let Calibration { layout, bindings, waiting, notice, .. } = calibration;
    let neutral = match layout {
        Layout::Sf6 => "Neutro (como no SF6)",
        Layout::Tekken => "Neutro (como no Tekken 8)",
        Layout::Strive | Layout::Granblue | Layout::Xko | Layout::Blazblue => "Neutro",
    };
    let up = if layout == Layout::Strive { "Cima vence (como no Strive)" } else { "Cima vence" };
    view! {
        <details class="calibrate">
            <summary>"Calibrar teclas e botões"</summary>
            <p class="calibrate__intro">
                "Use as mesmas teclas que você configurou no jogo. Clique em Trocar e aperte a tecla ou o botão. Cada controle guarda uma tecla e um botão de controle."
            </p>
            <p class="calibrate__intro">
                "O jogo também recebe o que você aperta. Se for ligar um atalho do app (Treino / Luta, Próximo combo, Zerar...) a um botão do controle, escolha um que não faça nada no jogo."
            </p>
            // monitor ao vivo: mostra o que chega, até o que não está ligado a nada
            <p class="aside calibrate__live" data-testid="monitor">
                <span class="calibrate__live-label">"Detectado: "</span>
                {move || {
                    raw.get().unwrap_or_else(|| "nada ainda. Aperte uma tecla ou um botão do controle.".to_owned())
                }}
            </p>
            <div class="calibrate__notices" aria-live="polite">
                {move || {
                    notice
                        .get()
                        .map(|n| {
                            view! {
                                <p class="aside aside--warn calibrate__notice">
                                    <span>{n.text}</span>
                                    <button type="button" class="link" on:click=move |_| calibration.undo()>"Desfazer"</button>
                                </p>
                            }
                        })
                }}
            </div>
            {move || {
                waiting
                    .get()
                    .map(|c| {
                        view! {
                            <p class="aside calibrate__wait" role="alert">
                                {format!("Aperte a tecla ou o botão de {}. Esc cancela.", control_label(layout, c))}
                            </p>
                        }
                    })
            }}
            <div class="calibrate__keys">
                <table class="settings calibrate__table">
                    <tbody>
                        {layout
                            .controls()
                            .iter()
                            .map(|&c| {
                                let label = control_label(layout, c);
                                view! {
                                    <tr>
                                        <th scope="row">{label}</th>
                                        <td data-testid=format!("binding-{}", c.id())>
                                            {move || {
                                                let l = bindings.with(|b| b.get(c).iter().map(binding_label).collect::<Vec<_>>().join(" · "));
                                                if l.is_empty() { "Nada".to_owned() } else { l }
                                            }}
                                        </td>
                                        <td>
                                            <button
                                                type="button"
                                                class="link"
                                                aria-label=format!("Trocar {label}")
                                                aria-pressed=move || (waiting.get() == Some(c)).to_string()
                                                on:click=move |_| waiting.set(Some(c))
                                            >
                                                "Trocar"
                                            </button>
                                        </td>
                                    </tr>
                                }
                            })
                            .collect_view()}
                    </tbody>
                </table>
            </div>
            <label class="calibrate__socd">
                <span>"Cima e baixo apertados juntos"</span>
                <select on:change=move |e| on_socd.run(SocdMode::load(Some(&event_target_value(&e))))>
                    {[(SocdMode::Neutral, neutral), (SocdMode::UpPriority, up)]
                        .into_iter()
                        .map(|(m, label)| {
                            view! { <option value=m.id() prop:selected=move || socd.get() == m>{label}</option> }
                        })
                        .collect_view()}
                </select>
            </label>
            <StickPanel sticks=calibration.sticks bindings=calibration.bindings />
            <CompactLook />
            <button type="button" class="link calibrate__reset" on:click=move |_| calibration.restore()>
                "Restaurar o padrão"
            </button>
        </details>
    }
}
