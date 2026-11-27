use regex::Regex;
use std::sync::LazyLock;

static TELEFONE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)\A(?P<numero>\+?(?:[0-9]+|\([0-9]{2,4}\))(?:[ .-]*(?:[0-9]+|\([0-9]{2,4}\)))*)(?:\s*(?:ramal|ext\.?|x)\s*[:.]?\s*[0-9]{1,8})?\z").unwrap()
});
static EMAIL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"\A[\p{L}\p{M}\p{N}!#$%&'*+/=?^_\x60{|}~-]+(?:\.[\p{L}\p{M}\p{N}!#$%&'*+/=?^_\x60{|}~-]+)*@(?:[\p{L}\p{N}](?:[\p{L}\p{M}\p{N}-]*[\p{L}\p{M}\p{N}])?\.)+[\p{L}\p{N}](?:[\p{L}\p{M}\p{N}-]*[\p{L}\p{M}\p{N}])?\z").unwrap()
});

pub fn telefone_valido(valor: &str) -> bool {
    let Some(partes) = TELEFONE.captures(valor) else {
        return false;
    };
    let numero = &partes["numero"];
    let digitos: Vec<_> = numero.bytes().filter(u8::is_ascii_digit).collect();

    if numero.starts_with('+') && !digitos.starts_with(b"55") {
        return (7..=15).contains(&digitos.len()) && digitos[0] != b'0';
    }
    let nacional = if numero.starts_with('+') {
        if !matches!(digitos.len(), 12 | 13) {
            return false;
        }
        &digitos[2..]
    } else if digitos.len() == 11
        && [b"0300", b"0500", b"0800", b"0900"]
            .iter()
            .any(|prefixo| digitos.starts_with(*prefixo))
    {
        return true;
    } else {
        &digitos
    };
    let assinante = match nacional {
        [ddd1, ddd2, restante @ ..] if matches!(nacional.len(), 10 | 11) => {
            if *ddd1 == b'0' || *ddd2 == b'0' {
                return false;
            }
            restante
        }
        _ => nacional,
    };
    matches!(assinante, [b'2'..=b'5', ..] if assinante.len() == 8)
        || matches!(assinante, [b'9', ..] if assinante.len() == 9)
}

pub fn email_valido(valor: &str) -> bool {
    valor.len() <= 254
        && EMAIL.is_match(valor)
        && valor.split_once('@').is_some_and(|(local, dominio)| {
            local.len() <= 64
                && dominio
                    .split('.')
                    .all(|rotulo| rotulo.chars().count() <= 63)
                && dominio
                    .rsplit('.')
                    .next()
                    .is_some_and(|final_dominio| final_dominio.chars().any(char::is_alphabetic))
        })
}

pub fn referencia_valida(valor: &str) -> bool {
    if valor.contains('@') && !valor.contains(char::is_whitespace) {
        return email_valido(valor);
    }
    if valor.bytes().any(|byte| byte.is_ascii_digit())
        && valor
            .bytes()
            .all(|byte| byte.is_ascii_digit() || b"+(). -".contains(&byte))
    {
        return telefone_valido(valor);
    }
    true
}
