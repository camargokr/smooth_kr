//! English is the source language; the key is the English text itself.
use std::collections::HashMap;
use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::OnceLock;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Tongue {
    English,
    Korean,
    Portuguese,
}

static TONGUE: AtomicU8 = AtomicU8::new(0);

pub fn set(t: Tongue) {
    TONGUE.store(t as u8, Ordering::Relaxed);
}
pub fn tongue() -> Tongue {
    match TONGUE.load(Ordering::Relaxed) {
        1 => Tongue::Korean,
        2 => Tongue::Portuguese,
        _ => Tongue::English,
    }
}

fn parse(text: &'static str) -> HashMap<&'static str, &'static str> {
    text.lines().filter_map(|l| l.split_once(" = ")).collect()
}
fn korean() -> &'static HashMap<&'static str, &'static str> {
    static T: OnceLock<HashMap<&'static str, &'static str>> = OnceLock::new();
    T.get_or_init(|| parse(include_str!("ko.txt")))
}
fn portuguese() -> &'static HashMap<&'static str, &'static str> {
    static T: OnceLock<HashMap<&'static str, &'static str>> = OnceLock::new();
    T.get_or_init(|| parse(include_str!("pt.txt")))
}

pub fn tr(en: &'static str) -> &'static str {
    let table = match tongue() {
        Tongue::English => return en,
        Tongue::Korean => korean(),
        Tongue::Portuguese => portuguese(),
    };
    table.get(en).copied().unwrap_or(en)
}
pub fn known(en: &str) -> bool {
    korean().contains_key(en) && portuguese().contains_key(en)
}

/// `n` of something: `plural(5, "window", "windows")`.
pub fn plural(n: u64, one: &str, many: &str) -> String {
    let english = if n == 1 { one } else { many };
    match tongue() {
        Tongue::English => format!("{n} {english}"),
        Tongue::Korean => match one {
            "window" => format!("창 {n}개"),
            "agent waits for you" => format!("대기 중인 에이전트 {n}개"),
            "agent at work" => format!("작업 중인 에이전트 {n}개"),
            "item" => format!("항목 {n}개"),
            "character" => format!("{n}자"),
            "reset left to use" => format!("남은 초기화 {n}회"),
            "account with limits" => format!("한도가 있는 계정 {n}개"),
            "day" => format!("{n}일"),
            _ => format!("{n} {english}"),
        },
        Tongue::Portuguese => {
            let (a, b) = match one {
                "window" => ("janela", "janelas"),
                "agent waits for you" => ("agente espera por você", "agentes esperam por você"),
                "agent at work" => ("agente trabalhando", "agentes trabalhando"),
                "item" => ("item", "itens"),
                "character" => ("caractere", "caracteres"),
                "reset left to use" => ("renovação disponível", "renovações disponíveis"),
                "account with limits" => ("conta com limites", "contas com limites"),
                "day" => ("dia", "dias"),
                _ => (one, many),
            };
            format!("{n} {}", if n == 1 { a } else { b })
        }
    }
}

const MONTHS: [&str; 12] = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];
const MONTHS_PT: [&str; 12] = ["Janeiro", "Fevereiro", "Março", "Abril", "Maio", "Junho", "Julho", "Agosto", "Setembro", "Outubro", "Novembro", "Dezembro"];
const MONTHS_KO: [&str; 12] = ["1월", "2월", "3월", "4월", "5월", "6월", "7월", "8월", "9월", "10월", "11월", "12월"];
const DAYS: [&str; 7] = ["Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday", "Sunday"];
const DAYS_PT: [&str; 7] = ["segunda-feira", "terça-feira", "quarta-feira", "quinta-feira", "sexta-feira", "sábado", "domingo"];
const DAYS_KO: [&str; 7] = ["월요일", "화요일", "수요일", "목요일", "금요일", "토요일", "일요일"];
const SHORT_PT: [&str; 7] = ["seg.", "ter.", "qua.", "qui.", "sex.", "sáb.", "dom."];
const SHORT_KO: [&str; 7] = ["월", "화", "수", "목", "금", "토", "일"];

pub fn weekday(w: usize) -> &'static str {
    match tongue() {
        Tongue::English => DAYS[w % 7],
        Tongue::Korean => DAYS_KO[w % 7],
        Tongue::Portuguese => DAYS_PT[w % 7],
    }
}
pub fn weekday_short(w: usize) -> &'static str {
    match tongue() {
        Tongue::English => &DAYS[w % 7][..3],
        Tongue::Korean => SHORT_KO[w % 7],
        Tongue::Portuguese => SHORT_PT[w % 7],
    }
}
pub fn month(m: u8) -> &'static str {
    let i = (m.max(1) as usize - 1) % 12;
    match tongue() {
        Tongue::English => MONTHS[i],
        Tongue::Korean => MONTHS_KO[i],
        Tongue::Portuguese => MONTHS_PT[i],
    }
}
/// The heading of a month in the calendar.
pub fn month_title(m: u8, year: impl std::fmt::Display) -> String {
    match tongue() {
        Tongue::English => format!("{} {year}", month(m)),
        Tongue::Korean => format!("{year}년 {}", month(m)),
        Tongue::Portuguese => format!("{} de {year}", month(m)),
    }
}
/// Names of days are written small in Portuguese, but not at the beginning of a line.
pub fn capital(s: &str) -> String {
    let mut c = s.chars();
    c.next().map_or(String::new(), |f| f.to_uppercase().collect::<String>() + c.as_str())
}
/// `Thursday, December 24` / `quinta-feira, 24 de dezembro`.
pub fn long_date(d: crate::date::Date) -> String {
    match tongue() {
        Tongue::English => format!("{}, {} {}", weekday(d.weekday()), month(d.m), d.d),
        Tongue::Korean => format!("{} {}일 {}", month(d.m), d.d, weekday(d.weekday())),
        Tongue::Portuguese => format!("{}, {} de {}", weekday(d.weekday()), d.d, month(d.m).to_lowercase()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn plurals_and_dates() {
        let f = |n| plural(n, "window", "windows");
        let day = crate::date::Date::new(2026, 12, 24);
        assert_eq!((f(1), f(2)), ("1 window".into(), "2 windows".into()));
        set(Tongue::Portuguese);
        assert_eq!((f(1), f(2)), ("1 janela".into(), "2 janelas".into()));
        assert_eq!(long_date(day), "quinta-feira, 24 de dezembro");
        set(Tongue::Korean);
        assert_eq!(long_date(day), "12월 24일 목요일");
        set(Tongue::English);
        assert_eq!(long_date(day), "Thursday, December 24");
    }
}
