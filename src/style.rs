use crate::i18n::tr;
use eframe::egui::*;
pub const INK: Color32 = Color32::from_rgb(24, 38, 61);
pub const NAVY: Color32 = Color32::from_rgb(18, 34, 53);
pub const SUB: Color32 = Color32::from_rgb(86, 105, 127);
pub const TEAL: Color32 = Color32::from_rgb(0, 115, 98);
pub const MINT: Color32 = Color32::from_rgb(93, 232, 193);
pub const PALE: Color32 = Color32::from_rgb(222, 247, 239);
pub const BG: Color32 = Color32::from_rgb(242, 246, 249);
pub const LINE: Color32 = Color32::from_rgb(218, 227, 234);
pub const WHITE: Color32 = Color32::WHITE;
pub fn setup(ctx: &Context) {
    let mut f = FontDefinitions::default();
    for (name, data) in [
        (
            "Lato",
            include_bytes!("../assets/Lato-Regular.ttf").as_slice(),
        ),
        ("Bold", include_bytes!("../assets/Lato-Bold.ttf").as_slice()),
        (
            "FA",
            include_bytes!("../assets/fontawesome-webfont.ttf").as_slice(),
        ),
    ] {
        f.font_data
            .insert(name.into(), FontData::from_static(data).into());
    }
    let base = f.families.get_mut(&FontFamily::Proportional).unwrap();
    base.insert(0, "Lato".into());
    base.insert(1, "FA".into());
    let mut bold = base.clone();
    bold.insert(0, "Bold".into());
    f.families.insert(FontFamily::Name("Bold".into()), bold);
    ctx.set_fonts(f);
    let mut s = Style {
        visuals: Visuals::light(),
        ..Default::default()
    };
    s.visuals.hyperlink_color = TEAL;
    s.visuals.override_text_color = Some(INK);
    s.visuals.panel_fill = BG;
    s.visuals.window_fill = WHITE;
    s.visuals.selection.bg_fill = Color32::from_rgb(156, 224, 208);
    s.visuals.selection.stroke = Stroke::new(1.5, TEAL);
    s.visuals.widgets.active.bg_fill = TEAL;
    s.visuals.widgets.hovered.bg_stroke = Stroke::new(1., TEAL);
    s.visuals.widgets.inactive.bg_fill = WHITE;
    s.visuals.widgets.inactive.bg_stroke = Stroke::new(1., LINE);
    s.visuals.widgets.noninteractive.bg_stroke = Stroke::new(1., LINE);
    s.visuals.widgets.inactive.weak_bg_fill = WHITE;
    s.visuals.extreme_bg_color = WHITE;
    s.spacing.item_spacing = vec2(9., 9.);
    s.spacing.button_padding = vec2(12., 8.);
    s.spacing.interact_size.y = 26.;
    s.spacing.window_margin = Margin::same(20);
    s.text_styles
        .insert(TextStyle::Body, FontId::proportional(15.));
    s.text_styles.insert(TextStyle::Button, font(14.));
    s.text_styles.insert(TextStyle::Heading, font(22.));
    ctx.set_style(s)
}
pub fn font(sz: f32) -> FontId {
    FontId::new(sz, FontFamily::Name("Bold".into()))
}
pub fn title(s: impl Into<String>, sz: f32, c: Color32) -> RichText {
    RichText::new(s).font(font(sz)).color(c)
}
pub fn muted(s: impl Into<String>) -> RichText {
    RichText::new(s).size(14.).color(SUB)
}
pub fn button(ui: &mut Ui, label: &str, main: bool) -> Response {
    ui.add(
        Button::new(title(label, 14., if main { WHITE } else { INK }))
            .min_size(vec2(0., 35.))
            .fill(if main { TEAL } else { WHITE })
            .corner_radius(8)
            .stroke(Stroke::new(1., if main { TEAL } else { LINE })),
    )
    .on_hover_cursor(CursorIcon::PointingHand)
}
pub fn destructive_button(ui: &mut Ui, label: &str) -> Response {
    ui.add(
        Button::new(title(label, 14., WHITE))
            .min_size(vec2(0., 35.))
            .fill(Color32::from_rgb(179, 43, 51))
            .corner_radius(8),
    )
    .on_hover_cursor(CursorIcon::PointingHand)
}

pub fn card() -> Frame {
    Frame::new()
        .fill(WHITE)
        .stroke(Stroke::new(1., LINE))
        .corner_radius(16)
        .inner_margin(24)
}
pub fn category(k: &str) -> &str {
    match k {
        "PERSON" => tr("Naam", "Name"),
        "FIRST_NAME" => tr("Voornaam", "First name"),
        "LAST_NAME" => tr("Achternaam", "Last name"),
        "COMPANY" => tr("Organisatie", "Organization"),
        "EMAIL_ADDRESS" => tr("E-mailadres", "Email address"),
        "ADDRESS" => tr("Adres", "Address"),
        "PHONE_NUMBER" => tr("Telefoon", "Phone number"),
        "DATE" => tr("Datum", "Date"),
        "DATE_OF_BIRTH" => tr("Geboortedatum", "Date of birth"),
        "AMOUNT" => tr("Bedrag", "Amount"),
        "PASSWORD" => tr("Wachtwoord", "Password"),
        "USERNAME" => tr("Gebruikersnaam", "Username"),
        "URL" => tr("Webadres", "Web address"),
        "IP_ADDRESS" => tr("IP-adres", "IP address"),
        "MAC_ADDRESS" => tr("MAC-adres", "MAC address"),
        "CREDIT_CARD" => tr("Creditcard", "Credit card"),
        "PASSPORT" => tr("Paspoort", "Passport"),
        "NATIONAL_ID" => tr("Identiteitsnummer", "National ID"),
        "KVK_NUMBER" => tr("KvK-nummer", "Chamber of Commerce ID"),
        "API_KEY" => tr("API-sleutel", "API key"),
        "CRYPTO_WALLET" => tr("Cryptowallet", "Crypto wallet"),
        "GPS_COORDINATES" => tr("Coördinaten", "Coordinates"),
        "INVOICE_NUMBER" => tr("Referentie", "Reference"),
        "ACCOUNT_NUMBER" => tr("Rekeningnummer", "Account number"),
        "EMPLOYEE_ID" => tr("Personeelsnummer", "Employee ID"),
        "HANDMATIG" => tr("Handmatig", "Manual"),
        _ => k,
    }
}
pub fn color(k: &str) -> Color32 {
    match k {
        "PERSON" | "FIRST_NAME" | "LAST_NAME" => Color32::from_rgb(108, 80, 190),
        "ADDRESS" | "COMPANY" => Color32::from_rgb(36, 104, 126),
        "EMAIL_ADDRESS" | "PHONE_NUMBER" => Color32::from_rgb(27, 102, 188),
        "IBAN" | "BSN" | "NATIONAL_ID" | "PASSWORD" | "API_KEY" => Color32::from_rgb(187, 58, 87),
        _ => TEAL,
    }
}
pub fn illustration(ui: &mut Ui) {
    let (r, _) = ui.allocate_exact_size(vec2(204., 122.), Sense::hover());
    let p = ui.painter();
    let o = r.center();
    let pt = |x, y| o + vec2(x, y);
    p.circle_filled(o, 57., PALE);
    for (x, y) in [(-79., -22.), (83., 19.), (65., -43.), (-66., 40.)] {
        p.line_segment([pt(x - 4., y), pt(x + 4., y)], Stroke::new(2., TEAL));
        p.line_segment([pt(x, y - 4.), pt(x, y + 4.)], Stroke::new(2., TEAL));
    }
    for (x, y, c) in [(-12., 6., TEAL), (10., -5., INK), (0., 0., WHITE)] {
        let rect = Rect::from_center_size(pt(x, y), vec2(72., 92.));
        p.rect(rect, 8., c, Stroke::new(1.5, INK), StrokeKind::Inside);
    }
    for (y, width) in [(-27., 25.), (-15., 50.), (-3., 37.), (9., 50.), (21., 30.)] {
        let active = y == -15. || y == 9.;
        p.rect_filled(
            Rect::from_min_size(pt(-25., y), vec2(width, if active { 7. } else { 4. })),
            2.,
            if active { INK } else { LINE },
        );
    }
    p.circle_filled(pt(36., 26.), 23., MINT);
    p.text(
        pt(36., 26.),
        Align2::CENTER_CENTER,
        "\u{f023}",
        FontId::proportional(26.),
        NAVY,
    );
}
pub fn settings_link(
    ui: &mut Ui,
    width: f32,
    icon: &str,
    heading: &str,
    details: [&str; 2],
) -> Response {
    let (r, response) = ui.allocate_exact_size(vec2(width, 86.), Sense::click());
    response.widget_info(|| WidgetInfo::labeled(WidgetType::Button, ui.is_enabled(), heading));
    let highlighted = response.hovered() || response.has_focus();
    let p = ui.painter();
    p.rect(
        r,
        12.,
        if highlighted {
            Color32::from_rgb(245, 253, 250)
        } else {
            WHITE
        },
        Stroke::new(1., if highlighted { TEAL } else { LINE }),
        StrokeKind::Inside,
    );
    let at = |x, y| r.min + vec2(x, y);
    p.text(
        at(16., 21.),
        Align2::LEFT_CENTER,
        icon,
        FontId::proportional(15.),
        TEAL,
    );
    p.text(at(39., 21.), Align2::LEFT_CENTER, heading, font(16.), INK);
    p.text(
        at(width - 17., 21.),
        Align2::RIGHT_CENTER,
        "\u{f105}",
        FontId::proportional(19.),
        TEAL,
    );
    for (i, line) in details.iter().enumerate() {
        p.text(
            at(16., 45. + 19. * i as f32),
            Align2::LEFT_CENTER,
            line,
            FontId::proportional(14.),
            SUB,
        );
    }
    response.on_hover_cursor(CursorIcon::PointingHand)
}
