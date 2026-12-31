//! Compare CellForge's logical column widths with the terminal's rendering.
use cellforge_core::{Buffer, Rect, Size, Style};
use std::io::{self, Write};

const COLUMNS: u16 = 8;
const SAMPLES: [(&str, &str); 4] = [
    ("CJK", "界"),
    ("combining", "e\u{301}"),
    ("flag", "🇯🇵"),
    ("ZWJ emoji", "👩‍💻"),
];

fn sample_row(sample: &str) -> (String, u16) {
    let mut buffer = Buffer::new(Size(COLUMNS, 1));
    let style = Style::default();
    // Reserve a column for the end marker, then use Buffer::write's actual
    // return value to place it. Do not count bytes or Unicode scalar values.
    let width = buffer.write(Rect(0, 0, COLUMNS - 1, 1), sample, style);
    buffer.write(Rect(width, 0, 1, 1), "^", style);
    (buffer.snapshot(), width)
}

fn write_ruler(mut out: impl Write) -> io::Result<()> {
    writeln!(out, "{:>12} |01234567|", "column")?;
    for (label, sample) in SAMPLES {
        let (row, width) = sample_row(sample);
        writeln!(out, "{label:>12} |{row}| width={width}")?;
    }
    Ok(())
}

fn main() -> io::Result<()> {
    write_ruler(io::stdout().lock())
}

#[test]
fn ruler_snapshot() -> io::Result<()> {
    let mut output = Vec::new();
    write_ruler(&mut output)?;
    assert_eq!(
        String::from_utf8(output).unwrap(),
        concat!(
            "      column |01234567|\n",
            "         CJK |界^     | width=2\n",
            "   combining |e\u{301}^      | width=1\n",
            "        flag |🇯🇵^     | width=2\n",
            "   ZWJ emoji |👩‍💻^     | width=2\n",
        )
    );
    Ok(())
}
