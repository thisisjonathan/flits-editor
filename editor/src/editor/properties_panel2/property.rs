use flits_core::{EditorColor, PreloaderType, TextAlign};

pub(super) struct Property<Model, ValueType, Settings = ()> {
    pub name: String,
    pub get: fn(model: &Model) -> ValueType,
    pub set: fn(model: &mut Model, value: ValueType),
    pub settings: Option<Settings>,
    pub invalid: bool,
}
impl<Model, ValueType, Settings> Property<Model, ValueType, Settings> {
    pub fn with_settings(mut self, settings: Settings) -> Box<Self> {
        self.settings = Some(settings);
        Box::new(self)
    }
    pub fn with_invalid(mut self, invalid: bool) -> Box<Self> {
        self.invalid = invalid;
        Box::new(self)
    }
}
impl<Model, ValueType, Settings> LabelWidth for Property<Model, ValueType, Settings> {
    fn label_width(&self) -> f32 {
        // estimate based on trail and error
        // doesn't need to be precise, just enough to switch layouts when there isn't enough space
        self.name.len() as f32 * 7.3
    }
}

pub(super) trait LabelWidth {
    fn label_width(&self) -> f32;
}
pub(super) trait PropertyTrait<Model>: LabelWidth {
    fn do_ui(&self, ui: &mut egui::Ui, model: &mut Model) -> (bool, bool);
    fn width(&self) -> f32 {
        self.label_width() + self.control_width()
    }
    fn control_width(&self) -> f32 {
        50.0
    }

    fn draw_width_debug_lines(&self, ui: &mut egui::Ui, pos: egui::Pos2) {
        ui.painter().extend(vec![egui::Shape::rect_filled(
            egui::Rect {
                min: pos,
                max: pos + egui::vec2(self.width(), 3.0),
            },
            0,
            egui::Color32::BLUE,
        )]);
        ui.painter().extend(vec![egui::Shape::rect_filled(
            egui::Rect {
                min: pos,
                max: pos + egui::vec2(self.label_width(), 3.0),
            },
            0,
            egui::Color32::GREEN,
        )]);
    }
}

pub(super) struct NumericPropertySettings<T> {
    pub minimum: Option<T>,
}
// we need to implement these all seperately instead of using a trait to prove
// the implementation doesn't overlap with EnumProperty
macro_rules! impl_numeric_properties {
    (for $($t:ty),+) => {
        $(
            impl<Model> PropertyTrait<Model> for Property<Model, $t, NumericPropertySettings<$t>> {
                fn do_ui(&self, ui: &mut egui::Ui, model: &mut Model) -> (bool, bool) {
                    ui.label(format!("{}:", self.name));
                    let mut value = (self.get)(&model);
                    let mut drag_value = egui::DragValue::new(&mut value);

                    if let Some(settings) = self.settings.as_ref() {
                        if let Some(minimum) = settings.minimum {
                            let max = <$t>::MAX;
                            drag_value = drag_value.range(minimum..=max);
                        }
                    }

                    // add a size to avoid changes to the size when the value is long
                    let response = ui.add_sized(egui::Vec2::new(50.0, 20.0), drag_value);
                    if response.changed() {
                        (self.set)(model, value);
                    }
                    (
                        response.changed(),
                        response.lost_focus() || response.drag_stopped(),
                    )
                }
            }
        )*
    }
}
impl_numeric_properties!(for f32, f64, u32);

pub(super) struct StringPropertySettings {
    pub multiline: bool,
}
impl<Model> PropertyTrait<Model> for Property<Model, String, StringPropertySettings> {
    fn do_ui(&self, ui: &mut egui::Ui, model: &mut Model) -> (bool, bool) {
        ui.label(format!("{}:", self.name));
        let mut value = (self.get)(&model);
        let mut text_edit = if self
            .settings
            .as_ref()
            .is_some_and(|settings| settings.multiline)
        {
            egui::TextEdit::multiline(&mut value).min_size(egui::Vec2::new(200.0, 0.0))
        } else {
            egui::TextEdit::singleline(&mut value).min_size(egui::Vec2::new(200.0, 0.0))
        };
        if self.invalid {
            text_edit = text_edit.text_color(ui.style().visuals.error_fg_color);
        }
        let response = ui.add(text_edit);
        if response.changed() {
            (self.set)(model, value);
        }
        (response.changed(), response.lost_focus())
    }
    fn control_width(&self) -> f32 {
        300.0
    }
}

impl<Model> PropertyTrait<Model> for Property<Model, bool> {
    fn do_ui(&self, ui: &mut egui::Ui, model: &mut Model) -> (bool, bool) {
        let mut value = (self.get)(&model);
        let response = ui.checkbox(&mut value, &self.name);
        if response.changed() {
            (self.set)(model, value);
        }
        (response.changed(), response.changed())
    }
    fn control_width(&self) -> f32 {
        20.0
    }
}

impl<Model, T: Default> PropertyTrait<Model> for Property<Model, Option<T>> {
    fn do_ui(&self, ui: &mut egui::Ui, model: &mut Model) -> (bool, bool) {
        let mut value = (self.get)(&model).is_some();
        let response = ui.checkbox(&mut value, &self.name);
        if response.changed() {
            if value {
                (self.set)(model, Some(T::default()));
            } else {
                (self.set)(model, None);
            }
        }
        (response.changed(), response.changed())
    }
}

trait EnumProperty: ToString + PartialEq + Clone
where
    Self: Sized,
{
    fn enumerate() -> Vec<Self>;
}
impl<Model, ValueType> PropertyTrait<Model> for Property<Model, ValueType>
where
    ValueType: EnumProperty,
{
    fn do_ui(&self, ui: &mut egui::Ui, model: &mut Model) -> (bool, bool) {
        ui.label(format!("{}:", self.name));
        let value_before = (self.get)(&model);
        let mut value = value_before.clone();
        egui::ComboBox::from_id_salt(&self.name)
            .selected_text(format!("{:}", value.to_string()))
            .show_ui(ui, |ui| {
                for variant in ValueType::enumerate() {
                    ui.selectable_value(&mut value, variant.clone(), variant.to_string());
                }
            });
        let changed = value != value_before;
        if changed {
            (self.set)(model, value);
        }
        (changed, changed)
    }
    fn control_width(&self) -> f32 {
        100.0
    }
}

impl<Model> PropertyTrait<Model> for Property<Model, EditorColor> {
    fn do_ui(&self, ui: &mut egui::Ui, model: &mut Model) -> (bool, bool) {
        ui.label(format!("{}:", self.name));

        let original_value = (self.get)(&model);
        let mut value = original_value.clone();

        let mut color = egui::Color32::from_rgba_unmultiplied(value.r, value.g, value.b, value.a);
        let response = egui::color_picker::color_edit_button_srgba(
            ui,
            &mut color,
            // the alpha doesn't do anything for all places we currently use the color picker
            egui::color_picker::Alpha::Opaque,
        );
        let color_data = color.to_srgba_unmultiplied();
        value.r = color_data[0];
        value.g = color_data[1];
        value.b = color_data[2];
        value.a = color_data[3];

        let changed = value != original_value;
        if changed {
            (self.set)(model, value);
        }

        // response.clicked_elsewhere() is true even when you don't have the color picker selected
        // and you click anywhere in the program
        // TODO: this causes unnecessary commits, but a commit without changes is a noop so it might not be a problem?
        // response.clicked_elsewhere() is false when you press escape, we need to handle that seperately
        // might be fixed after the popup refactor in egui: https://github.com/emilk/egui/issues/5189
        (
            changed,
            ui.input(|i| i.key_pressed(egui::Key::Escape)) || response.clicked_elsewhere(),
        )
    }
}

impl EnumProperty for PreloaderType {
    fn enumerate() -> Vec<Self> {
        vec![
            PreloaderType::None,
            PreloaderType::StartAfterLoading,
            PreloaderType::WithPlayButton,
        ]
    }
}
impl EnumProperty for TextAlign {
    fn enumerate() -> Vec<Self> {
        vec![
            TextAlign::Left,
            TextAlign::Right,
            TextAlign::Center,
            TextAlign::Justify,
        ]
    }
}

macro_rules! property {
    ($name:literal, $model: ident, $type:expr ) => {
        Box::new(Property {
            name: $name.into(),
            get: |$model: &Self| $type.clone(),
            set: |$model: &mut Self, value| $type = value,
            settings: None,
            invalid: false,
        })
    };
}
pub(super) use property;

/// A property that's inside an option. Only create the property when the option is Some.
macro_rules! property_option {
    ($name:literal, $model: ident, $option:expr, $inner_model: ident, $type:expr ) => {
        Box::new(Property {
            name: $name.into(),
            get: |$model: &Self| {
                let $inner_model = $option.as_ref().unwrap();
                $type.clone()
            },
            set: |$model: &mut Self, value| {
                let $inner_model = $option.as_mut().unwrap();
                $type = value;
            },
            settings: None,
            invalid: false,
        })
    };
}
pub(super) use property_option;
