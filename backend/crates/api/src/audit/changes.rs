//! O que mudou numa ação: `{ "<campo>": { "from": <valor>, "to": <valor> } }`,
//! só com os campos que mudaram. Os nomes são os do JSON do DTO de escrita da
//! rota (os que o front já conhece); objeto dentro de objeto vira caminho com
//! ponto (`check_in.minutes`), lista é comparada inteira. Texto longo (acima
//! de `LONG_TEXT` caracteres: descrição, regras em Markdown) e o que se marca
//! com `opaque` (imagens) entram como `{}`, "mudou" sem os valores. Segredo
//! (webhook, token, senha, email de outra pessoa) sai com `without`.

use serde::Serialize;
use serde_json::{Map, Value};

/// Acima disso (em caracteres), o texto entra sem os valores.
pub const LONG_TEXT: usize = 200;

/// Os campos que mudaram. Monte com `between` (ou `of`), depois `without` e
/// `opaque`; `set` e `mark` acrescentam um campo à mão.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Changes(Map<String, Value>);

impl Changes {
    pub fn new() -> Self {
        Self::default()
    }

    /// Compara o antes e o depois (o mesmo struct serializado). Campo que só
    /// existe de um lado conta como `null` do outro.
    pub fn between(before: &Value, after: &Value) -> Self {
        let mut changes = Self::new();
        changes.compare("", before, after);
        changes
    }

    /// `between` dos dois serializados.
    pub fn of<T: Serialize>(before: &T, after: &T) -> Self {
        let json = |v: &T| serde_json::to_value(v).expect("o DTO vira JSON");
        Self::between(&json(before), &json(after))
    }

    /// Tira os campos (e o que estiver dentro deles): segredos e o que não
    /// interessa ao registro.
    pub fn without(mut self, fields: &[&str]) -> Self {
        self.0
            .retain(|key, _| !fields.iter().any(|f| within(key, f)));
        self
    }

    /// Os campos (e o que estiver dentro deles) entram como `{}`: mudou, sem
    /// os valores (imagens).
    pub fn opaque(mut self, fields: &[&str]) -> Self {
        for field in fields {
            let before = self.0.len();
            self.0.retain(|key, _| !within(key, field));
            if self.0.len() < before {
                self.0
                    .insert((*field).to_owned(), Value::Object(Map::new()));
            }
        }
        self
    }

    /// Um campo à mão, com a regra do texto longo; igual dos dois lados, não
    /// entra.
    pub fn set(mut self, field: &str, from: impl Serialize, to: impl Serialize) -> Self {
        let from = serde_json::to_value(from).expect("o valor vira JSON");
        let to = serde_json::to_value(to).expect("o valor vira JSON");
        if from != to {
            self.insert(field.to_owned(), from, to);
        }
        self
    }

    /// Um campo que mudou, sem os valores (`{}`).
    pub fn mark(mut self, field: &str) -> Self {
        self.0.insert(field.to_owned(), Value::Object(Map::new()));
        self
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// Os nomes dos campos que mudaram.
    pub fn fields(&self) -> impl Iterator<Item = &str> {
        self.0.keys().map(String::as_str)
    }

    pub fn into_value(self) -> Value {
        Value::Object(self.0)
    }

    fn compare(&mut self, path: &str, before: &Value, after: &Value) {
        match (before, after) {
            (Value::Object(a), Value::Object(b)) => {
                let keys = a.keys().chain(b.keys().filter(|k| !a.contains_key(*k)));
                for key in keys {
                    let child = if path.is_empty() {
                        key.clone()
                    } else {
                        format!("{path}.{key}")
                    };
                    let null = Value::Null;
                    self.compare(
                        &child,
                        a.get(key).unwrap_or(&null),
                        b.get(key).unwrap_or(&null),
                    );
                }
            }
            (a, b) if a != b => self.insert(path.to_owned(), a.clone(), b.clone()),
            _ => {}
        }
    }

    fn insert(&mut self, field: String, from: Value, to: Value) {
        let value = if is_long(&from) || is_long(&to) {
            Value::Object(Map::new())
        } else {
            let mut pair = Map::new();
            pair.insert("from".into(), from);
            pair.insert("to".into(), to);
            Value::Object(pair)
        };
        self.0.insert(field, value);
    }
}

fn is_long(value: &Value) -> bool {
    value
        .as_str()
        .is_some_and(|s| s.chars().count() > LONG_TEXT)
}

/// `key` é o campo `field` ou está dentro dele (`field.x`).
fn within(key: &str, field: &str) -> bool {
    key.strip_prefix(field)
        .is_some_and(|rest| rest.is_empty() || rest.starts_with('.'))
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn only_what_changed() {
        let before = json!({ "name": "Copa", "slots": 16, "public": true, "maps": ["a", "b"] });
        let after = json!({ "name": "Copa", "slots": 32, "public": true, "maps": ["b", "a"] });
        assert_eq!(
            Changes::between(&before, &after).into_value(),
            json!({
                "slots": { "from": 16, "to": 32 },
                "maps": { "from": ["a", "b"], "to": ["b", "a"] },
            })
        );
        assert!(Changes::between(&before, &before).is_empty());
    }

    #[test]
    fn missing_is_null_and_nested_objects_become_paths() {
        let before = json!({ "check_in": { "minutes": 15, "open": true }, "logo": null });
        let after = json!({ "check_in": { "minutes": 30, "open": true }, "extra": 1 });
        assert_eq!(
            Changes::between(&before, &after).into_value(),
            json!({
                "check_in.minutes": { "from": 15, "to": 30 },
                "extra": { "from": null, "to": 1 },
            })
        );
        // Objeto que aparece ou some é comparado inteiro.
        let changes = Changes::between(&json!({ "a": null }), &json!({ "a": { "b": 1 } }));
        assert_eq!(
            changes.into_value(),
            json!({ "a": { "from": null, "to": { "b": 1 } } })
        );
    }

    #[test]
    fn long_text_goes_without_values() {
        let long = "x".repeat(LONG_TEXT + 1);
        let limit = "é".repeat(LONG_TEXT);
        let before = json!({ "description": "curta", "rules": limit });
        let after = json!({ "description": long, "rules": "" });
        assert_eq!(
            Changes::between(&before, &after).into_value(),
            json!({ "description": {}, "rules": { "from": limit, "to": "" } })
        );
        assert_eq!(
            Changes::new().set("rules", &long, "").into_value(),
            json!({ "rules": {} })
        );
    }

    #[test]
    fn omitted_and_opaque_fields() {
        let before = json!({ "webhook": { "url": "a" }, "cover": { "key": "x", "w": 1 }, "n": 1 });
        let after = json!({ "webhook": { "url": "b" }, "cover": { "key": "y", "w": 2 }, "n": 2 });
        let changes = Changes::between(&before, &after)
            .without(&["webhook"])
            .opaque(&["cover", "absent"]);
        assert_eq!(
            changes.into_value(),
            json!({ "cover": {}, "n": { "from": 1, "to": 2 } })
        );
        // `without` não leva o campo de nome parecido.
        let changes = Changes::between(&json!({ "name": 1, "names": 1 }), &json!({}));
        assert_eq!(
            changes.without(&["name"]).fields().collect::<Vec<_>>(),
            ["names"]
        );
    }

    #[test]
    fn by_hand() {
        let changes = Changes::new()
            .set("role", "player", "organizer")
            .set("same", 1, 1)
            .mark("logo");
        assert_eq!(
            changes.into_value(),
            json!({ "role": { "from": "player", "to": "organizer" }, "logo": {} })
        );
    }
}
