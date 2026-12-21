//! Travessia do plano (caronte.tsx:35-46): as três margens estacionar → empacotar → retomar, com o óbolo onde o
//! plano está e o fio entre elas. O Hades-UI v0.3.1 não tem o fio `frouxo` (esperando) nem a travessia: os dois
//! ficam aqui, só com tokens da paleta.

use std::rc::Rc;

use gpui::{
    App, ElementId, InteractiveElement, IntoElement, ParentElement, RenderOnce,
    StatefulInteractiveElement, Styled, Window, div, px,
};
use hades_ui::components::{Fio, FioState};
use hades_ui::palette;
use hades_ui::tokens::{size, space};

use crate::vm::{EtapaTravessia, FioTravessia, Marco, Margem, fio_travessia};

type AoIr = Rc<dyn Fn(Margem, &mut Window, &mut App)>;

/// Tracejado do fio frouxo: traço de 3 px e vão de 4 px (`.fio[data-s=frouxo]` do painel).
const TRACO: f32 = 3.0;
const VAO: f32 = 4.0;
const TRACOS: usize = 64;

#[derive(IntoElement)]
pub struct Travessia {
    etapas: [EtapaTravessia; 3],
    ao_ir: Option<AoIr>,
}

impl Travessia {
    pub fn new(etapas: [EtapaTravessia; 3]) -> Self {
        Self {
            etapas,
            ao_ir: None,
        }
    }

    /// Clique numa margem: o chamador abre a tela dela.
    pub fn ao_ir(mut self, f: impl Fn(Margem, &mut Window, &mut App) + 'static) -> Self {
        self.ao_ir = Some(Rc::new(f));
        self
    }
}

fn marco(m: Marco, cx: &App) -> gpui::Div {
    let p = palette(cx);
    match m {
        Marco::Feito => div().flex_none().size(px(8.0)).bg(p.fg),
        Marco::Aqui => div().flex_none().size(px(10.0)).bg(p.metal_ink),
        Marco::Falta => div()
            .flex_none()
            .size(px(8.0))
            .border_1()
            .border_color(p.border_strong),
    }
}

fn fio(id: ElementId, estado: FioTravessia, cx: &App) -> gpui::AnyElement {
    match estado {
        FioTravessia::Parado => Fio::new(id, FioState::Parado).into_any_element(),
        FioTravessia::Medido => Fio::new(id, FioState::Medido).into_any_element(),
        FioTravessia::Frouxo => {
            let cor = palette(cx).muted_fg.opacity(0.75);
            div()
                .w_full()
                .h(px(1.0))
                .flex()
                .gap(px(VAO))
                .overflow_hidden()
                .children((0..TRACOS).map(|_| div().flex_none().w(px(TRACO)).h_full().bg(cor)))
                .into_any_element()
        }
    }
}

impl RenderOnce for Travessia {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let p = palette(cx);
        let mut linha = div().flex().items_start().gap(px(space::LG)).w_full();
        for (i, e) in self.etapas.iter().enumerate() {
            if i > 0 {
                let antes = &self.etapas[i - 1];
                linha = linha.child(div().flex_1().min_w(px(32.0)).mt(px(9.0)).child(fio(
                    ElementId::Name(format!("travessia-fio-{i}").into()),
                    fio_travessia(antes.marco, e.marco),
                    cx,
                )));
            }
            let nome_cor = if e.marco == Marco::Falta {
                p.muted_fg
            } else {
                p.fg
            };
            let mut margem = div()
                .id(ElementId::Name(
                    format!("travessia-{}", e.margem.nome()).into(),
                ))
                .flex()
                .flex_col()
                .flex_none()
                .gap(px(2.0))
                .cursor_pointer()
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(space::SM))
                        .text_size(px(size::LABEL))
                        .text_color(nome_cor)
                        .child(marco(e.marco, cx))
                        .child(e.margem.nome()),
                )
                .child(
                    div()
                        .text_size(px(size::META))
                        .text_color(p.muted_fg)
                        .child(e.estado.clone()),
                );
            if let Some(f) = self.ao_ir.clone() {
                let alvo = e.margem;
                margem = margem.on_click(move |_, window, cx| f(alvo, window, cx));
            }
            linha = linha.child(margem);
        }
        linha
    }
}
