//! Unit tests for `strip_formatting` and `truncate_str`.

use rust_mc_status::{strip_formatting, truncate_str};

// ─── strip_formatting ─────────────────────────────────────────────────────────

#[test]
fn empty_string_returns_empty() {
    assert_eq!(strip_formatting(""), "");
}

#[test]
fn plain_text_unchanged() {
    assert_eq!(strip_formatting("Hello World"), "Hello World");
}

#[test]
fn single_color_code_removed() {
    assert_eq!(strip_formatting("§aGreen"), "Green");
}

#[test]
fn multiple_color_codes_removed() {
    assert_eq!(strip_formatting("§aGreen §cRed"), "Green Red");
}

#[test]
fn leading_codes_removed() {
    assert_eq!(strip_formatting("§f  §aHello"), "Hello");
}

#[test]
fn newline_collapses_to_space() {
    assert_eq!(strip_formatting("Line1\nLine2"), "Line1 Line2");
}

#[test]
fn hypixel_motd_strips_correctly() {
    let raw = "§f                 §aHypixel Network §c[1.8/1.21]\n§b§lEASTER EVENT";
    assert_eq!(
        strip_formatting(raw),
        "Hypixel Network [1.8/1.21] EASTER EVENT"
    );
}

#[test]
fn formatting_codes_bold_italic_removed() {
    // §l = bold, §o = italic, §r = reset
    assert_eq!(strip_formatting("§lBold §oItalic§r"), "Bold Italic");
}

#[test]
fn consecutive_codes_with_no_text_become_empty() {
    assert_eq!(strip_formatting("§a§b§c§d"), "");
}

#[test]
fn only_section_sign_at_end_does_not_panic() {
    // §  at end of string with nothing after — should not panic
    let result = strip_formatting("Hello§");
    // The § consumes the next char (none in this case), rest is empty
    assert_eq!(result, "Hello");
}

#[test]
fn whitespace_runs_collapsed() {
    assert_eq!(strip_formatting("a   b   c"), "a b c");
}

#[test]
fn tab_treated_as_whitespace() {
    assert_eq!(strip_formatting("a\tb"), "a b");
}

#[test]
fn cyrillic_text_preserved() {
    assert_eq!(strip_formatting("§aПривет мир"), "Привет мир");
}

#[test]
fn emoji_preserved() {
    assert_eq!(strip_formatting("§aHello 🌍"), "Hello 🌍");
}

#[test]
fn only_whitespace_returns_empty() {
    assert_eq!(strip_formatting("   \n\t  "), "");
}

// ─── truncate_str ─────────────────────────────────────────────────────────────

#[test]
fn truncate_ascii_shorter_than_limit_unchanged() {
    assert_eq!(truncate_str("hello", 10), "hello");
}

#[test]
fn truncate_ascii_exact_limit_unchanged() {
    assert_eq!(truncate_str("hello", 5), "hello");
}

#[test]
fn truncate_ascii_longer_than_limit() {
    assert_eq!(truncate_str("hello world", 5), "hello");
}

#[test]
fn truncate_zero_returns_empty() {
    assert_eq!(truncate_str("hello", 0), "");
}

#[test]
fn truncate_cyrillic_on_char_boundary() {
    // "Привет, мир!" — each char is 2 bytes; must not cut mid-char
    assert_eq!(truncate_str("Привет, мир!", 7), "Привет,");
}

#[test]
fn truncate_cjk_on_char_boundary() {
    // Each CJK character is 3 bytes
    assert_eq!(truncate_str("日本語テスト", 3), "日本語");
}

#[test]
fn truncate_emoji_on_char_boundary() {
    // Emoji are 4 bytes each — must not split
    assert_eq!(truncate_str("hello 🌍 world", 7), "hello 🌍");
}

#[test]
fn truncate_empty_string_returns_empty() {
    assert_eq!(truncate_str("", 5), "");
}

#[test]
fn truncate_mixed_ascii_and_multibyte() {
    let s = "AB日CD";
    // chars: A B 日 C D  → limit 3 = "AB日"
    assert_eq!(truncate_str(s, 3), "AB日");
}
