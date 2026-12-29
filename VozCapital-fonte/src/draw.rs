use super::*;
use vozcapital::Canvas;

pub struct Board {
    crop: Option<([f32; 2], [f32; 2])>,
    canvas: Canvas,
    texture: Option<egui::TextureHandle>,
    changed: bool,
    color: [u8; 4],
    width: u32,
    label: String,
    selection: Option<i64>,
    awaiting: bool,
    confirm: bool,
    consent: bool,
    active: bool,

    zoom: f32,
}
impl Default for Board {
    fn default() -> Self {
        Self {
            canvas: Canvas::blank(1280, 720).unwrap(),
            texture: None,
            changed: true,
            color: [215, 61, 69, 255],
            width: 8,
            label: String::new(),
            selection: None,
            awaiting: false,
            confirm: false,
            consent: false,
            active: false,
            crop: None,
            zoom: 1.,
        }
    }
}
impl Board {
    pub fn wait_for_text(&mut self) {
        self.awaiting = true;
    }
    pub fn is_waiting(&self) -> bool {
        self.awaiting
    }
    pub fn receive(&mut self, entry: &mut Entry) -> Result<(), String> {
        if !self.awaiting {
            return Ok(());
        }
        self.awaiting = false;
        entry.drawing = self.canvas.png()?;
        self.selection = Some(entry.id);
        self.label = entry.text.clone();
        Ok(())
    }
    pub fn cancel(&mut self) {
        self.awaiting = false;
    }
    pub fn reset(&mut self, canvas: Canvas, entry: Option<(i64, String)>) {
        self.canvas = canvas;
        self.texture = None;
        self.changed = true;
        self.confirm = false;
        self.zoom = 1.;
        self.crop = None;
        self.consent = false;
        self.selection = entry.as_ref().map(|v| v.0);
        self.label = entry.map(|v| v.1).unwrap_or_default();
    }
    pub fn import(&mut self, p: &std::path::Path) -> Result<(), String> {
        let meta = std::fs::metadata(p).map_err(|e| e.to_string())?;
        if !meta.is_file() || meta.len() > 32 * 1024 * 1024 {
            return Err("Escolha uma imagem de até 32 MB.".into());
        }
        let frame = Canvas::import(&std::fs::read(p).map_err(|e| e.to_string())?)?;
        self.reset(frame, None);
        Ok(())
    }
    fn render(&mut self, ui: &mut egui::Ui) {
        let [w, h] = self.canvas.size();
        if self.changed || self.texture.is_none() {
            let image = egui::ColorImage::from_rgba_unmultiplied([w, h], self.canvas.pixels());
            if let Some(t) = &mut self.texture {
                t.set(image, egui::TextureOptions::LINEAR)
            } else {
                self.texture = Some(ui.ctx().load_texture(
                    "draw",
                    image,
                    egui::TextureOptions::LINEAR,
                ));
            }
            self.changed = false;
        }
        let ratio = (ui.available_width() / w as f32).min(310. / h as f32) * self.zoom;
        let size = Vec2::new(w as f32, h as f32) * ratio;
        let (rect, response) = ui.allocate_exact_size(size, egui::Sense::click_and_drag());
        ui.painter().image(
            self.texture.as_ref().unwrap().id(),
            rect,
            egui::Rect::from_min_max(egui::Pos2::ZERO, egui::pos2(1., 1.)),
            Color32::WHITE,
        );
        if let Some((from, to)) = &mut self.crop {
            if let Some(p) = response.interact_pointer_pos() {
                let v = ((p - rect.min) / size).clamp(Vec2::ZERO, Vec2::splat(1.));
                if response.drag_started() {
                    let first = ui.input(|i| i.pointer.press_origin()).unwrap_or(p);
                    let start = ((first - rect.min) / size).clamp(Vec2::ZERO, Vec2::splat(1.));
                    *from = [start.x, start.y];
                }
                if response.dragged() || response.drag_stopped() {
                    *to = [v.x, v.y];
                }
            }
            let point = |v: [f32; 2]| rect.min + egui::vec2(v[0], v[1]) * size;
            let region = egui::Rect::from_two_pos(point(*from), point(*to));
            ui.painter().rect_filled(
                region,
                0.,
                Color32::from_rgba_unmultiplied(40, 190, 178, 36),
            );
            ui.painter()
                .rect_stroke(region, 0., egui::Stroke::new(2_f32, ACCENT));
            response.on_hover_cursor(egui::CursorIcon::Crosshair);
            return;
        }
        if !ui.input(|i| i.pointer.primary_down()) {
            self.active = false;
        }
        if let Some(p) = response.interact_pointer_pos() {
            let q = (p - rect.min) / size;
            if response.clicked()
                || response.drag_started()
                || (!self.active && response.is_pointer_button_down_on())
            {
                self.canvas.begin(q.x, q.y, self.color, self.width);
                self.active = true;
                self.changed = true;
            } else if self.active && response.dragged() {
                self.canvas.trace(q.x, q.y);
                self.changed = true;
            }
        }
        response.on_hover_cursor(egui::CursorIcon::Crosshair);
        if self.changed {
            ui.ctx().request_repaint();
        }
    }
}
pub fn picture(path: &std::path::Path) -> bool {
    path.extension()
        .and_then(|x| x.to_str())
        .is_some_and(|x| matches!(x.to_lowercase().as_str(), "jpeg" | "jpg" | "png"))
}
impl App {
    pub fn open_media(&mut self, path: &std::path::Path) {
        if picture(path) {
            self.page = 7;
            if self.board.canvas.has_strokes() {
                self.notice = "Exporte ou limpe o quadro antes de trocar a imagem.".into();
                return;
            }
            self.notice = self.board.import(path).err().unwrap_or_default();
        } else {
            self.process(read_audio(path), "Arquivo".into(), 0);
        }
    }
    pub fn draw_page(&mut self, ui: &mut egui::Ui) {
        let b = &mut self.board;
        let idle = self.phase == Phase::Idle;
        let mut start = false;
        if let Some((a, bottom)) = b.crop {
            ui.horizontal_wrapped(|ui| {
                ui.label("Arraste para delimitar uma área. Nada será salvo sem confirmação.");
                if ui.button("Aplicar recorte").clicked() {
                    match b.canvas.region(a, bottom) {
                        Ok(c) => {
                            let selected = b.selection.zip(Some(b.label.clone()));
                            let original = b.label.clone();
                            b.reset(c, selected);
                            b.label = original;
                        }
                        Err(e) => self.notice = e,
                    }
                }
                if ui.button("Cancelar seleção").clicked() {
                    b.crop = None;
                }
            });
        } else {
            ui.horizontal_wrapped(|ui|{
                if ui.add_enabled(idle,egui::Button::new("Recortar região")).clicked(){b.crop=Some(([0.15,0.15],[0.85,0.85]));}
                if ui.add_enabled(idle,egui::Button::new("Capturar região…")).clicked(){b.consent=true;self.notice="Escolha explicitamente apenas a região desejada. A nova imagem substitui o quadro.".into();}
                if ui.add_enabled(idle,egui::Button::new("Descartar quadro")).clicked(){b.confirm=true;}
            });
        }
        if b.consent && idle {
            ui.label("A captura abre um seletor do sistema e substitui o quadro após a seleção. Somente prossiga com conteúdo autorizado.");
            if ui.button("Voltar sem capturar").clicked() {
                b.consent = false;
            }
            ui.horizontal_wrapped(|ui| {
                if ui.button("Selecionar região da tela agora").clicked() {
                    match capture_area() {
                        Ok(Some(image)) => {
                            b.reset(image, None);
                            self.notice =
                                "Prévia local • revise ou descarte antes de anexar.".into()
                        }
                        Ok(None) => self.notice = "Seleção cancelada.".into(),
                        Err(e) => self.notice = e,
                    }
                    b.consent = false;
                }
            });
        }
        ui.horizontal_wrapped(|ui| {
            if ui
                .add_enabled(idle, egui::Button::new("Importar imagem…"))
                .clicked()
            {
                if b.canvas.has_strokes() {
                    self.notice = "Exporte ou limpe o quadro antes de trocar a imagem.".into();
                } else if let Some(p) = rfd::FileDialog::new()
                    .add_filter("Imagem", &["png", "jpg", "jpeg"])
                    .pick_file()
                {
                    self.notice = b.import(&p).err().unwrap_or_default();
                }
            }
            if ui
                .add_enabled(idle, egui::Button::new("Novo quadro"))
                .clicked()
            {
                b.confirm = true;
            }
            if ui
                .add_enabled(b.canvas.has_strokes(), egui::Button::new("Desfazer  ⌘ Z"))
                .clicked()
                || (!ui.ctx().wants_keyboard_input()
                    && ui.input(|i| i.modifiers.command && i.key_pressed(egui::Key::Z)))
            {
                b.canvas.undo();
                b.changed = true;
            }
            ui.separator();
            for rgb in [
                [215, 61, 69],
                [32, 109, 206],
                [11, 138, 115],
                [224, 137, 21],
                [29, 35, 46],
                [255, 255, 255],
            ] {
                let [r, g, bl] = rgb;
                if ui
                    .add(
                        egui::Button::new("  ")
                            .fill(Color32::from_rgb(r, g, bl))
                            .min_size(Vec2::splat(23.))
                            .stroke(egui::Stroke::new(
                                if b.color[..3] == rgb { 2.5_f32 } else { 0. },
                                ui.visuals().text_color(),
                            ))
                            .rounding(11.),
                    )
                    .clicked()
                {
                    b.color = [r, g, bl, 255];
                }
            }
            ui.add(egui::Slider::new(&mut b.width, 2..=38).suffix(" px"));
        });
        if b.confirm {
            ui.horizontal(|ui| {
                ui.label("Descartar o quadro atual?");
                if ui.button("Criar em branco").clicked() {
                    *b = Board::default();
                }
                if ui.button("Continuar editando").clicked() {
                    b.consent = false;
                }
            });
        }
        ui.add_space(3.);
        card(ui).show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            egui::ScrollArea::both()
                .id_salt("canvas")
                .max_height(325.)
                .auto_shrink([false, false])
                .drag_to_scroll(false)
                .show(ui, |ui| {
                    b.render(ui);
                });
            ui.horizontal(|ui| {
                let [w, h] = b.canvas.size();
                metadata(ui, format!("{w} × {h}"));
                if ui.small_button("−").clicked() {
                    b.zoom = (b.zoom - 0.25).max(1.);
                }
                if ui.small_button("Ajustar").clicked() {
                    b.zoom = 1.;
                }
                if ui.small_button("+").clicked() {
                    b.zoom = (b.zoom + 0.25).min(4.);
                }
                metadata(ui, "Arraste uma imagem PNG ou JPEG para cá");
            });
        });
        ui.horizontal_wrapped(|ui| {
            if primary(
                ui,
                match self.phase {
                    Phase::Idle => "Ditar legenda",
                    Phase::Listening => "Concluir",
                    _ => "Transcrevendo…",
                },
            ) {
                start = true;
            }
            if ui.button("Exportar PNG").clicked() {
                self.notice = match b.canvas.png() {
                    Ok(p) => save_file("Anotação.png", &p),
                    Err(e) => e,
                }
            }
            let drag = ui
                .add(
                    egui::Button::new("Arrastar resultado  ↗").sense(egui::Sense::click_and_drag()),
                )
                .on_hover_text("Solte a imagem e o texto em um aplicativo que aceite PNG.");
            if drag.drag_started() {
                self.notice = match b.canvas.png().and_then(|p| mac::drag_png(&p, &b.label)) {
                    Ok(()) => "Arraste iniciado.".into(),
                    Err(e) => e,
                };
            }
        });
        if self.locked || !self.db.history {
            metadata(
                ui,
                "Histórico indisponível para novas notas. Exporte o resultado.",
            );
        }
        ui.add(
            egui::TextEdit::multiline(&mut b.label)
                .desired_width(f32::INFINITY)
                .desired_rows(2)
                .hint_text("Escreva ou dite uma legenda para acompanhar a imagem"),
        );
        ui.horizontal_wrapped(|ui| {
            egui::ComboBox::from_id_salt("entry")
                .width(245.)
                .selected_text(
                    b.selection
                        .and_then(|id| self.db.entries.iter().find(|e| e.id == id))
                        .map(|e| e.text.chars().take(30).collect::<String>())
                        .unwrap_or_else(|| "Escolher um ditado".into()),
                )
                .show_ui(ui, |ui| {
                    for e in &self.db.entries {
                        if ui
                            .selectable_value(
                                &mut b.selection,
                                Some(e.id),
                                format!(
                                    "{}  •  {}",
                                    e.time,
                                    e.text.chars().take(35).collect::<String>()
                                ),
                            )
                            .clicked()
                        {
                            b.label = e.text.clone();
                        }
                    }
                });
            if ui
                .add_enabled(
                    idle && !self.locked && b.selection.is_some(),
                    egui::Button::new("Anexar ao ditado"),
                )
                .clicked()
            {
                if let Some(e) = self
                    .db
                    .entries
                    .iter_mut()
                    .find(|e| Some(e.id) == b.selection)
                {
                    match b.canvas.png() {
                        Ok(p) => {
                            e.drawing = p;
                            self.dirty = true;
                            self.notice = "Imagem anexada ao histórico.".into();
                        }
                        Err(err) => self.notice = err,
                    }
                } else {
                    self.notice = "Selecione um ditado existente.".into()
                }
            }
            if ui
                .add_enabled(
                    idle && !self.locked && self.db.history && !b.label.trim().is_empty(),
                    egui::Button::new("Salvar nova nota"),
                )
                .clicked()
            {
                match b.canvas.png().and_then(|png| {
                    let mut note = Data::default();
                    note.add(b.label.clone(), vec![])?;
                    let mut entry = note.entries.remove(0);
                    entry.source = "Desenho".into();
                    entry.drawing = png;
                    Ok(entry)
                }) {
                    Ok(e) => {
                        b.selection = Some(e.id);
                        self.db.entries.insert(0, e);
                        self.dirty = true;
                        self.notice = "Nota salva.".into()
                    }
                    Err(e) => self.notice = e,
                }
            }
        });
        if start {
            if self.phase == Phase::Idle {
                b.wait_for_text();

                self.toggle();
                if self.phase == Phase::Idle {
                    self.board.cancel();
                }
            } else if self.phase == Phase::Listening {
                self.toggle();
            }
        }
    }
}

fn capture_area() -> Result<Option<Canvas>, String> {
    let path = std::env::temp_dir().join(format!(
        "vozcapital-{}-{}",
        std::process::id(),
        chrono::Utc::now().timestamp_micros()
    ));
    let mut dir = std::fs::DirBuilder::new();
    #[cfg(unix)]
    {
        use std::os::unix::fs::DirBuilderExt;
        dir.mode(0o700);
    }
    dir.create(&path).map_err(|e| e.to_string())?;
    let out = path.join("area.png");
    let result = (|| {
        #[cfg(target_os = "macos")]
        let status = Command::new("/usr/sbin/screencapture")
            .args(["-i", "-s", "-x", "-t", "png"])
            .arg(&out)
            .status();
        #[cfg(target_os = "linux")]
        let status = Command::new("gnome-screenshot")
            .args(["-a", "-f"])
            .arg(&out)
            .status()
            .or_else(|_| {
                Command::new("spectacle")
                    .args(["-b", "-r", "-n", "-o"])
                    .arg(&out)
                    .status()
            });
        #[cfg(windows)]
        let status = Command::new("SnippingTool.exe").args(["/A"]).status();
        let status = status.map_err(|_| {
            "Seletor do sistema indisponível. Importe uma imagem e escolha Recortar região."
                .to_string()
        })?;
        #[cfg(windows)]
        if status.success() {
            return Err("Salve a seleção no Recorte do Windows e use Importar imagem. A área de transferência não foi lida.".into());
        }
        if !status.success() || !out.is_file() {
            return Ok(None);
        }
        let bytes = std::fs::read(&out).map_err(|e| e.to_string())?;
        Canvas::import(&bytes).map(Some)
    })();
    let _ = std::fs::remove_file(out);
    let _ = std::fs::remove_dir(path);
    result
}
