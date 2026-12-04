//! The link's numbers, shown over the video on Ctrl+Alt+I (or from the
//! start with `stats: true` in station.yaml): the round trip to the
//! server, the video's jitter, what was lost, the bitrate received, the
//! frames shown each second, the server's encoder and its time per frame,
//! and the decoder here (docs/improvements.md, "Diagnóstico de latência").
//!
//! Once a second the link asks `webrtcbin` for its statistics and sends a
//! `ping` on the WebSocket, which the server answers with a `pong` that
//! carries its encoder's time (an older server does not answer: no round
//! trip then). The frames are counted where they are shown (`Station`).

/// What the link measured over the last second.
#[derive(Debug, Clone, Default)]
pub struct Stats {
    pub rtt_ms: Option<f64>,
    pub jitter_ms: Option<f64>,
    pub lost: Option<i64>,
    pub kbps: Option<f64>,
    /// The server's encoder, and its median and worst time a frame.
    pub encoder: Option<String>,
    pub encode_ms: Option<(f64, f64)>,
}

impl Stats {
    /// The overlay's lines; `fps` and `size` from the station, `decoder` its own.
    pub fn text(&self, fps: f64, size: (u32, u32), decoder: &str) -> String {
        let ms = |v: Option<f64>| v.map_or("?".to_owned(), |v| format!("{v:.1} ms"));
        let rate = self.kbps.map_or("?".to_owned(), |k| {
            if k >= 1000.0 {
                format!("{:.1} Mbit/s", k / 1000.0)
            } else {
                format!("{k:.0} kbit/s")
            }
        });
        let encode = match (&self.encoder, self.encode_ms) {
            (Some(name), Some((median, worst))) => format!("{name}, {median:.1} ms ({worst:.0} worst)"),
            (Some(name), None) => name.clone(),
            _ => "?".into(),
        };
        format!(
            "round trip  {}\njitter      {}   lost {}\nreceived    {rate}\nvideo       {}×{}  {fps:.0} fps\nencoder     {encode}\ndecoder     {decoder}",
            ms(self.rtt_ms),
            ms(self.jitter_ms),
            self.lost.map_or("?".to_owned(), |l| l.to_string()),
            size.0,
            size.1,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lines() {
        let s = Stats {
            rtt_ms: Some(2.04),
            jitter_ms: Some(0.5),
            lost: Some(0),
            kbps: Some(12_345.0),
            encoder: Some("VA-API".into()),
            encode_ms: Some((4.2, 9.0)),
        };
        let text = s.text(59.6, (1920, 1080), "VA-API");
        assert!(text.contains("2.0 ms"));
        assert!(text.contains("12.3 Mbit/s"));
        assert!(text.contains("1920×1080  60 fps"));
        assert!(text.contains("VA-API, 4.2 ms (9 worst)"));
        assert_eq!(text.lines().count(), 6);
        assert!(Stats::default().text(0.0, (0, 0), "x").contains("round trip  ?"));
    }
}
