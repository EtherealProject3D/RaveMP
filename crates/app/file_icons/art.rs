//! Replaceable vector artwork for file icons. Coordinates use a 100 unit grid.
const COLORS: [(&str, &str, &str); 4] = [
    ("#18c865", "#00864a", "#8affac"),
    ("#315cff", "#1836e6", "#59e5ff"),
    ("#ac50ff", "#6520cb", "#edbaff"),
    ("#ffac28", "#c86200", "#ffe3a0"),
];

fn symbol(group: usize, color: &str, outline: bool) -> String {
    let fill = if outline { "none" } else { color };
    let stroke = if outline { color } else { "none" };
    let shape = match group {
        0 => format!(
            r##"<path d="M-29 19L-10 -10Q-8 -13 -5 -10L3 1L10 -7Q12 -9 14 -6L30 19Z" fill="{fill}" stroke="{stroke}"/><circle cx="14" cy="-17" r="7" fill="{}" stroke="{stroke}"/>"##,
            if outline { "none" } else { "#ffda4b" }
        ),
        1 => format!(
            r#"<path d="M-15 -21Q-15 -26 -9 -23L23 -3Q27 0 23 3L-9 23Q-15 26 -15 21Z" fill="{fill}" stroke="{stroke}"/>"#
        ),
        2 => format!(
            r#"<path d="M-24 -6V6M-12 -16V16M0 -23V23M12 -13V13M24 -6V6" stroke="{color}" stroke-width="6.8"/>"#
        ),
        _ => format!(
            r#"<path d="M-30 -17H-9M-30 -3H-13M-30 11H-19M1 14V-13L24 -19V8" fill="none" stroke="{color}" stroke-width="6"/><g fill="{color}"><ellipse cx="-5" cy="15" rx="9" ry="7"/><ellipse cx="18" cy="9" rx="9" ry="7"/></g>"#
        ),
    };
    format!(r#"<g stroke-width="5" stroke-linejoin="round" stroke-linecap="round">{shape}</g>"#)
}

pub fn svg(style: usize, group: usize, ext: &str, small: bool) -> String {
    let (bright, deep, light) = COLORS[group];
    let mut body = format!(
        r##"<defs>
    <linearGradient id="shade" x2="0.2" y2="1"><stop stop-color="{bright}"/><stop offset="1" stop-color="{deep}"/></linearGradient>
    <linearGradient id="glass" x2="0" y2="1"><stop stop-color="{light}" stop-opacity=".68"/><stop offset=".44" stop-color="white" stop-opacity="0"/><stop offset=".78" stop-color="black" stop-opacity=".19"/><stop offset="1" stop-color="{light}" stop-opacity=".3"/></linearGradient>
    </defs>"##
    );
    let (x, y, zoom, color, tx, ty, ink) = match style {
        0 => {
            body.push_str(r##"<path d="M18 3H67L88 24V91Q88 97 82 97H18Q12 97 12 91V9Q12 3 18 3" fill="#fcfcff" stroke="#b8bfce"/><path d="M67 3V19Q67 24 72 24H88" fill="#c5cddc"/>"##);
            let top = if small { 79 } else { 65 };
            body.push_str(&format!(
                r#"<path d="M12 {top}H88V91Q88 97 82 97H18Q12 97 12 91Z" fill="url(#shade)"/>"#
            ));
            (
                50,
                if small { 46 } else { 37 },
                if small { 1.06 } else { 0.88 },
                deep,
                50,
                89,
                "white",
            )
        }
        1 => {
            body.push_str(&format!(r#"<rect x="3" y="3" width="94" height="94" rx="21" fill="url(#shade)" stroke="{light}" stroke-width="1.5"/><rect x="5" y="5" width="90" height="90" rx="19" fill="url(#glass)"/>"#));
            (
                50,
                if small { 50 } else { 34 },
                if small { 1.18 } else { 0.89 },
                "white",
                50,
                85,
                "white",
            )
        }
        2 => {
            let (top, bottom, bar) = if small { (17, 83, 32) } else { (10, 87, 23) };
            body.push_str(&format!(
                r#"<g transform="translate(23 0) skewX(-16)">
            <rect x="-3" y="{bar}" width="7" height="43" rx="2.8" fill="{light}"/>
            <rect x="8" y="{top}" width="9" height="66" rx="3" fill="{light}"/>
            <rect x="21" y="{top}" width="58" height="{}" rx="6" fill="url(#shade)"/></g>"#,
                bottom - top
            ));
            if !small {
                body.push_str(r##"<g transform="translate(23 0) skewX(-16)"><rect x="21" y="59" width="58" height="30" rx="5" fill="#222531" stroke="#ffffff" stroke-opacity=".16"/></g>"##);
            }
            (
                if small { 59 } else { 62 },
                if small { 50 } else { 35 },
                if small { 0.87 } else { 0.73 },
                light,
                52,
                81,
                "white",
            )
        }
        _ => (
            50,
            if small { 50 } else { 34 },
            if small { 1.41 } else { 1.03 },
            bright,
            50,
            91,
            bright,
        ),
    };
    body.push_str(&format!(
        r#"<g transform="translate({x} {y}) scale({zoom})">{}</g>"#,
        symbol(group, color, style == 3)
    ));
    if !small {
        let font = match (style, ext.len()) {
            (2, 4) => 16,
            (2, _) => 20,
            (_, 4) => 20,
            _ => 24,
        };
        body.push_str(&format!(r#"<text x="{tx}" y="{ty}" text-anchor="middle" font-family="Segoe UI" font-weight="700" font-size="{font}" fill="{ink}">{}</text>"#,ext.to_ascii_uppercase()));
    }
    format!(r#"<svg xmlns="http://www.w3.org/2000/svg" width="100" height="100">{body}</svg>"#)
}
