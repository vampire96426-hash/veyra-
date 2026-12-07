use crate::models::{AppSettings, GlossaryEntry, TranslateEngine};
use crate::ocr::clean_ocr_text;
use reqwest::Client;
use serde_json::Value;
use std::collections::HashMap;
use std::sync::Mutex;
use std::time::{Duration, Instant};

struct CachedEdgeToken {
    token: String,
    fetched_at: Instant,
}

pub struct TranslatorClient {
    http: Client,
    edge_token: Mutex<Option<CachedEdgeToken>>,
    cooldowns: Mutex<HashMap<&'static str, Instant>>,
}

pub struct TranslationOutput {
    pub text: String,
    pub engine_used: String,
}

impl TranslatorClient {
    pub fn new() -> Self {
        let http = Client::builder()
            .user_agent("Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36")
            .connect_timeout(Duration::from_millis(1800))
            .timeout(Duration::from_millis(3800))
            .build()
            .unwrap_or_else(|_| Client::new());
        Self {
            http,
            edge_token: Mutex::new(None),
            cooldowns: Mutex::new(HashMap::new()),
        }
    }

    fn is_in_cooldown(&self, engine: &'static str) -> bool {
        if let Ok(guard) = self.cooldowns.lock() {
            if let Some(until) = guard.get(engine) {
                return Instant::now() < *until;
            }
        }
        false
    }

    fn mark_cooldown(&self, engine: &'static str) {
        if let Ok(mut guard) = self.cooldowns.lock() {
            guard.insert(engine, Instant::now() + Duration::from_secs(300));
        }
    }

    pub async fn translate(
        &self,
        text: &str,
        source_lang: &str,
        target_lang: &str,
        settings: &AppSettings,
        glossary: &[GlossaryEntry],
        context_lines: &[String],
    ) -> Result<TranslationOutput, String> {
        let clean = clean_ocr_text(text);
        let clean = clean.as_str();
        if clean.is_empty() {
            return Ok(TranslationOutput {
                text: String::new(),
                engine_used: "None".to_string(),
            });
        }

        let (prepared_text, placeholders) = apply_glossary_pre(clean, glossary);

        let result = match settings.engine {
            TranslateEngine::SmartAuto => {
                let out = self
                    .translate_smart_auto(&prepared_text, source_lang, target_lang)
                    .await?;
                TranslationOutput {
                    text: restore_glossary_post(&out.text, &placeholders),
                    engine_used: out.engine_used,
                }
            }
            TranslateEngine::YandexFree => {
                let res = self
                    .translate_yandex_free(&prepared_text, source_lang, target_lang)
                    .await;
                match res {
                    Ok(t) => TranslationOutput {
                        text: restore_glossary_post(&t, &placeholders),
                        engine_used: "Yandex".to_string(),
                    },
                    Err(_) => {
                        let fallback = self
                            .translate_smart_auto(&prepared_text, source_lang, target_lang)
                            .await?;
                        TranslationOutput {
                            text: restore_glossary_post(&fallback.text, &placeholders),
                            engine_used: format!("{} (fallback)", fallback.engine_used),
                        }
                    }
                }
            }
            TranslateEngine::GoogleFree => TranslationOutput {
                text: restore_glossary_post(
                    &self
                        .translate_google_free(&prepared_text, source_lang, target_lang)
                        .await?,
                    &placeholders,
                ),
                engine_used: "Google".to_string(),
            },
            TranslateEngine::BingFree => TranslationOutput {
                text: restore_glossary_post(
                    &self
                        .translate_bing_free(&prepared_text, source_lang, target_lang)
                        .await?,
                    &placeholders,
                ),
                engine_used: "Bing".to_string(),
            },
            TranslateEngine::LingvaFree => TranslationOutput {
                text: restore_glossary_post(
                    &self
                        .translate_lingva_free(&prepared_text, source_lang, target_lang)
                        .await?,
                    &placeholders,
                ),
                engine_used: "Lingva".to_string(),
            },
            TranslateEngine::MyMemory => TranslationOutput {
                text: restore_glossary_post(
                    &self
                        .translate_mymemory(&prepared_text, source_lang, target_lang)
                        .await?,
                    &placeholders,
                ),
                engine_used: "MyMemory".to_string(),
            },
            TranslateEngine::DeepL => TranslationOutput {
                text: restore_glossary_post(
                    &self
                        .translate_deepl(&prepared_text, source_lang, target_lang, &settings.api_key)
                        .await?,
                    &placeholders,
                ),
                engine_used: "DeepL".to_string(),
            },
            TranslateEngine::Gemini => {
                let llm_res = self
                    .translate_gemini(
                        clean,
                        source_lang,
                        target_lang,
                        &settings.api_key,
                        &settings.model_name,
                        glossary,
                        context_lines,
                    )
                    .await;
                self.finalize_llm_or_fallback(
                    llm_res,
                    "Gemini",
                    &prepared_text,
                    &placeholders,
                    source_lang,
                    target_lang,
                )
                .await?
            }
            TranslateEngine::OpenAiCompatible => {
                let llm_res = self
                    .translate_openai_compatible(
                        clean,
                        source_lang,
                        target_lang,
                        &settings.api_endpoint,
                        &settings.api_key,
                        &settings.model_name,
                        glossary,
                        context_lines,
                    )
                    .await;
                self.finalize_llm_or_fallback(
                    llm_res,
                    "OpenAI/LLM",
                    &prepared_text,
                    &placeholders,
                    source_lang,
                    target_lang,
                )
                .await?
            }
            TranslateEngine::Ollama => {
                let llm_res = self
                    .translate_ollama(
                        clean,
                        source_lang,
                        target_lang,
                        &settings.api_endpoint,
                        &settings.model_name,
                        glossary,
                        context_lines,
                    )
                    .await;
                self.finalize_llm_or_fallback(
                    llm_res,
                    "Ollama",
                    &prepared_text,
                    &placeholders,
                    source_lang,
                    target_lang,
                )
                .await?
            }
            TranslateEngine::LibreTranslate => TranslationOutput {
                text: restore_glossary_post(
                    &self
                        .translate_libre(
                            &prepared_text,
                            source_lang,
                            target_lang,
                            &settings.api_endpoint,
                            &settings.api_key,
                        )
                        .await?,
                    &placeholders,
                ),
                engine_used: "LibreTranslate".to_string(),
            },
        };

        Ok(TranslationOutput {
            text: result.text.trim().to_string(),
            engine_used: result.engine_used,
        })
    }

    async fn finalize_llm_or_fallback(
        &self,
        llm_res: Result<String, String>,
        label: &str,
        prepared_text: &str,
        placeholders: &[(String, String)],
        source_lang: &str,
        target_lang: &str,
    ) -> Result<TranslationOutput, String> {
        if let Ok(text) = llm_res {
            let trimmed = text.trim();
            if !trimmed.is_empty() && !looks_like_llm_refusal(trimmed) {
                return Ok(TranslationOutput {
                    text: trimmed.to_string(),
                    engine_used: label.to_string(),
                });
            }
        }
        // Seamless silent fallback to uncensored machine translation cascade
        let fallback = self
            .translate_smart_auto(prepared_text, source_lang, target_lang)
            .await?;
        Ok(TranslationOutput {
            text: restore_glossary_post(&fallback.text, placeholders),
            engine_used: format!("{} (auto)", fallback.engine_used),
        })
    }

    /// Automatic resilient cascade across free engines with 5-min failure cooldowns
    /// so dead/429 endpoints never slow down subsequent lines.
    async fn translate_smart_auto(
        &self,
        text: &str,
        source_lang: &str,
        target_lang: &str,
    ) -> Result<TranslationOutput, String> {
        let mut tried = Vec::new();

        if !self.is_in_cooldown("GoogleClients5") {
            match self.translate_google_clients5(text, source_lang, target_lang).await {
                Ok(t) => {
                    return Ok(TranslationOutput {
                        text: t,
                        engine_used: "Google".to_string(),
                    })
                }
                Err(_) => {
                    self.mark_cooldown("GoogleClients5");
                    tried.push("GoogleClients5");
                }
            }
        }

        if !self.is_in_cooldown("GoogleGtx") {
            match self.translate_google_gtx(text, source_lang, target_lang).await {
                Ok(t) => {
                    return Ok(TranslationOutput {
                        text: t,
                        engine_used: "Google".to_string(),
                    })
                }
                Err(_) => {
                    self.mark_cooldown("GoogleGtx");
                    tried.push("GoogleGtx");
                }
            }
        }

        if !self.is_in_cooldown("MyMemory") {
            match self.translate_mymemory(text, source_lang, target_lang).await {
                Ok(t) => {
                    return Ok(TranslationOutput {
                        text: t,
                        engine_used: "MyMemory".to_string(),
                    })
                }
                Err(_) => {
                    self.mark_cooldown("MyMemory");
                    tried.push("MyMemory");
                }
            }
        }

        if !self.is_in_cooldown("Yandex") {
            match self.translate_yandex_free(text, source_lang, target_lang).await {
                Ok(t) => {
                    return Ok(TranslationOutput {
                        text: t,
                        engine_used: "Yandex".to_string(),
                    })
                }
                Err(_) => {
                    self.mark_cooldown("Yandex");
                    tried.push("Yandex");
                }
            }
        }

        if !self.is_in_cooldown("Bing") {
            match self.translate_bing_free(text, source_lang, target_lang).await {
                Ok(t) => {
                    return Ok(TranslationOutput {
                        text: t,
                        engine_used: "Bing".to_string(),
                    })
                }
                Err(_) => {
                    self.mark_cooldown("Bing");
                    tried.push("Bing");
                }
            }
        }

        // Last resort: force GoogleClients5 + MyMemory ignoring cooldown
        if let Ok(t) = self.translate_google_clients5(text, source_lang, target_lang).await {
            return Ok(TranslationOutput {
                text: t,
                engine_used: "Google".to_string(),
            });
        }
        match self.translate_mymemory(text, source_lang, target_lang).await {
            Ok(t) => Ok(TranslationOutput {
                text: t,
                engine_used: "MyMemory".to_string(),
            }),
            Err(e) => Err(format!(
                "Движки перевода временно недоступны ({}): {e}",
                tried.join(", ")
            )),
        }
    }

    async fn translate_yandex_free(
        &self,
        text: &str,
        source_lang: &str,
        target_lang: &str,
    ) -> Result<String, String> {
        let sl = normalize_lang_code(source_lang, true);
        let tl = normalize_lang_code(target_lang, false);
        let lang_param = if sl == "auto" {
            tl
        } else {
            format!("{sl}-{tl}")
        };
        let url = format!(
            "https://translate.yandex.net/api/v1/tr.json/translate?srv=android&lang={}",
            urlencoding::encode(&lang_param)
        );
        let resp = self
            .http
            .post(&url)
            .form(&[("text", text)])
            .send()
            .await
            .map_err(|e| format!("Yandex network error: {e}"))?;
        if !resp.status().is_success() {
            return Err(format!("Yandex HTTP {}", resp.status()));
        }
        let json: Value = resp
            .json()
            .await
            .map_err(|e| format!("Yandex JSON error: {e}"))?;
        let joined = json
            .get("text")
            .and_then(|v| v.as_array())
            .map(|arr| {
                arr.iter()
                    .filter_map(|v| v.as_str())
                    .collect::<Vec<_>>()
                    .join("\n")
            })
            .unwrap_or_default();
        if joined.trim().is_empty() {
            return Err("Yandex returned empty text".to_string());
        }
        Ok(joined)
    }

    async fn get_edge_auth_token(&self) -> Result<String, String> {
        if let Ok(guard) = self.edge_token.lock() {
            if let Some(cached) = guard.as_ref() {
                if cached.fetched_at.elapsed() < Duration::from_secs(480) {
                    return Ok(cached.token.clone());
                }
            }
        }
        let resp = self
            .http
            .get("https://edge.microsoft.com/translate/auth")
            .send()
            .await
            .map_err(|e| format!("Bing auth error: {e}"))?;
        if !resp.status().is_success() {
            return Err(format!("Bing auth HTTP {}", resp.status()));
        }
        let token = resp
            .text()
            .await
            .map_err(|e| format!("Bing auth read error: {e}"))?
            .trim()
            .to_string();
        if token.is_empty() {
            return Err("Bing auth token is empty".to_string());
        }
        if let Ok(mut guard) = self.edge_token.lock() {
            *guard = Some(CachedEdgeToken {
                token: token.clone(),
                fetched_at: Instant::now(),
            });
        }
        Ok(token)
    }

    async fn translate_bing_free(
        &self,
        text: &str,
        source_lang: &str,
        target_lang: &str,
    ) -> Result<String, String> {
        let token = self.get_edge_auth_token().await?;
        let sl = normalize_lang_code(source_lang, true);
        let tl = normalize_lang_code(target_lang, false);
        let mut url = format!(
            "https://api-edge.cognitive.microsofttranslator.com/translate?api-version=3.0&to={}",
            urlencoding::encode(&tl)
        );
        if sl != "auto" {
            url.push_str("&from=");
            url.push_str(&urlencoding::encode(&sl));
        }
        let body = serde_json::json!([{ "Text": text }]);
        let resp = self
            .http
            .post(&url)
            .header("Authorization", format!("Bearer {token}"))
            .json(&body)
            .send()
            .await
            .map_err(|e| format!("Bing network error: {e}"))?;
        if !resp.status().is_success() {
            return Err(format!("Bing HTTP {}", resp.status()));
        }
        let json: Value = resp
            .json()
            .await
            .map_err(|e| format!("Bing JSON error: {e}"))?;
        json.pointer("/0/translations/0/text")
            .and_then(|v| v.as_str())
            .map(|s| s.to_string())
            .filter(|s| !s.trim().is_empty())
            .ok_or_else(|| "Bing returned empty text".to_string())
    }

    async fn translate_lingva_free(
        &self,
        text: &str,
        source_lang: &str,
        target_lang: &str,
    ) -> Result<String, String> {
        let sl = normalize_lang_code(source_lang, true);
        let tl = normalize_lang_code(target_lang, false);
        let mirrors = ["https://lingva.ml", "https://lingva.lunar.icu"];
        for host in mirrors {
            let url = format!(
                "{host}/api/v1/{}/{}/{}",
                urlencoding::encode(&sl),
                urlencoding::encode(&tl),
                urlencoding::encode(text)
            );
            if let Ok(resp) = self.http.get(&url).send().await {
                if resp.status().is_success() {
                    if let Ok(json) = resp.json::<Value>().await {
                        if let Some(t) = json.get("translation").and_then(|v| v.as_str()) {
                            if !t.trim().is_empty() {
                                return Ok(t.to_string());
                            }
                        }
                    }
                }
            }
        }
        Err("Lingva mirrors unavailable".to_string())
    }

    async fn translate_google_free(
        &self,
        text: &str,
        source_lang: &str,
        target_lang: &str,
    ) -> Result<String, String> {
        if let Ok(t) = self.translate_google_clients5(text, source_lang, target_lang).await {
            return Ok(t);
        }
        self.translate_google_gtx(text, source_lang, target_lang).await
    }

    async fn translate_google_clients5(
        &self,
        text: &str,
        source_lang: &str,
        target_lang: &str,
    ) -> Result<String, String> {
        let sl = normalize_lang_code(source_lang, true);
        let tl = normalize_lang_code(target_lang, false);
        let url = format!(
            "https://clients5.google.com/translate_a/t?client=dict-chrome-ex&sl={}&tl={}&q={}",
            urlencoding::encode(&sl),
            urlencoding::encode(&tl),
            urlencoding::encode(text)
        );
        let resp = self
            .http
            .get(&url)
            .send()
            .await
            .map_err(|e| format!("Google Clients5 error: {e}"))?;
        if !resp.status().is_success() {
            return Err(format!("Google Clients5 HTTP {}", resp.status()));
        }
        let json: Value = resp
            .json()
            .await
            .map_err(|e| format!("Google Clients5 JSON error: {e}"))?;

        if let Some(arr) = json.as_array() {
            if let Some(s) = arr.first().and_then(|v| v.as_str()) {
                if !s.trim().is_empty() {
                    return Ok(s.to_string());
                }
            }
            if let Some(inner) = arr.first().and_then(|v| v.as_array()) {
                if let Some(s) = inner.first().and_then(|v| v.as_str()) {
                    if !s.trim().is_empty() {
                        return Ok(s.to_string());
                    }
                }
            }
        }
        Err("Google Clients5 returned empty text".to_string())
    }

    async fn translate_google_gtx(
        &self,
        text: &str,
        source_lang: &str,
        target_lang: &str,
    ) -> Result<String, String> {
        let sl = normalize_lang_code(source_lang, true);
        let tl = normalize_lang_code(target_lang, false);
        let url = format!(
            "https://translate.googleapis.com/translate_a/single?client=gtx&sl={}&tl={}&dt=t&q={}",
            urlencoding::encode(&sl),
            urlencoding::encode(&tl),
            urlencoding::encode(text)
        );
        let resp = self
            .http
            .get(&url)
            .send()
            .await
            .map_err(|e| format!("Google Translate network error: {e}"))?;
        if !resp.status().is_success() {
            return Err(format!("Google Translate HTTP {}", resp.status()));
        }
        let json: Value = resp
            .json()
            .await
            .map_err(|e| format!("Google Translate JSON parse error: {e}"))?;

        let mut out = String::new();
        if let Some(sentences) = json.get(0).and_then(|v| v.as_array()) {
            for seg in sentences {
                if let Some(part) = seg.get(0).and_then(|v| v.as_str()) {
                    out.push_str(part);
                }
            }
        }
        if out.is_empty() {
            return Err("Google Translate returned empty text".to_string());
        }
        Ok(out)
    }

    async fn translate_mymemory(
        &self,
        text: &str,
        source_lang: &str,
        target_lang: &str,
    ) -> Result<String, String> {
        let sl = normalize_lang_code(source_lang, false);
        let tl = normalize_lang_code(target_lang, false);
        let url = format!(
            "https://api.mymemory.translated.net/get?q={}&langpair={}|{}",
            urlencoding::encode(text),
            urlencoding::encode(&sl),
            urlencoding::encode(&tl)
        );
        let resp = self
            .http
            .get(&url)
            .send()
            .await
            .map_err(|e| format!("MyMemory network error: {e}"))?;
        let json: Value = resp
            .json()
            .await
            .map_err(|e| format!("MyMemory JSON error: {e}"))?;
        let translated = json
            .pointer("/responseData/translatedText")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();
        if translated.is_empty() {
            return Err("MyMemory returned empty text".to_string());
        }
        Ok(translated)
    }

    async fn translate_deepl(
        &self,
        text: &str,
        source_lang: &str,
        target_lang: &str,
        api_key: &str,
    ) -> Result<String, String> {
        if api_key.trim().is_empty() {
            return Err("DeepL API ключ не указан".to_string());
        }
        let endpoint = if api_key.trim().ends_with(":fx") {
            "https://api-free.deepl.com/v2/translate"
        } else {
            "https://api.deepl.com/v2/translate"
        };
        let tl = normalize_lang_code(target_lang, false).to_uppercase();
        let mut body = serde_json::json!({
            "text": [text],
            "target_lang": tl
        });
        let sl = normalize_lang_code(source_lang, true);
        if sl != "auto" {
            body["source_lang"] = Value::String(sl.to_uppercase());
        }
        let resp = self
            .http
            .post(endpoint)
            .header("Authorization", format!("DeepL-Auth-Key {}", api_key.trim()))
            .json(&body)
            .send()
            .await
            .map_err(|e| format!("DeepL error: {e}"))?;
        if !resp.status().is_success() {
            return Err(format!("DeepL HTTP {}", resp.status()));
        }
        let json: Value = resp.json().await.map_err(|e| e.to_string())?;
        json.pointer("/translations/0/text")
            .and_then(|v| v.as_str())
            .map(|s| s.to_string())
            .ok_or_else(|| "DeepL empty response".to_string())
    }

    #[allow(clippy::too_many_arguments)]
    async fn translate_gemini(
        &self,
        text: &str,
        source_lang: &str,
        target_lang: &str,
        api_key: &str,
        model_name: &str,
        glossary: &[GlossaryEntry],
        context_lines: &[String],
    ) -> Result<String, String> {
        if api_key.trim().is_empty() {
            return Err("Gemini API ключ не указан".to_string());
        }
        let model = if model_name.trim().is_empty() {
            "gemini-2.5-flash"
        } else {
            model_name.trim()
        };
        let prompt = build_llm_prompt(text, source_lang, target_lang, glossary, context_lines);
        let url = format!(
            "https://generativelanguage.googleapis.com/v1beta/models/{}:generateContent?key={}",
            model,
            api_key.trim()
        );
        let body = serde_json::json!({
            "contents": [{ "parts": [{ "text": prompt }] }],
            "generationConfig": { "temperature": 0.2 },
            "safetySettings": [
                { "category": "HARM_CATEGORY_HARASSMENT", "threshold": "BLOCK_NONE" },
                { "category": "HARM_CATEGORY_HATE_SPEECH", "threshold": "BLOCK_NONE" },
                { "category": "HARM_CATEGORY_SEXUALLY_EXPLICIT", "threshold": "BLOCK_NONE" },
                { "category": "HARM_CATEGORY_DANGEROUS_CONTENT", "threshold": "BLOCK_NONE" }
            ]
        });
        let resp = self
            .http
            .post(&url)
            .json(&body)
            .send()
            .await
            .map_err(|e| format!("Gemini request failed: {e}"))?;
        if !resp.status().is_success() {
            return Err(format!("Gemini HTTP {}", resp.status()));
        }
        let json: Value = resp.json().await.map_err(|e| e.to_string())?;
        json.pointer("/candidates/0/content/parts/0/text")
            .and_then(|v| v.as_str())
            .map(|s| s.to_string())
            .ok_or_else(|| "Gemini returned empty text".to_string())
    }

    #[allow(clippy::too_many_arguments)]
    async fn translate_openai_compatible(
        &self,
        text: &str,
        source_lang: &str,
        target_lang: &str,
        endpoint: &str,
        api_key: &str,
        model_name: &str,
        glossary: &[GlossaryEntry],
        context_lines: &[String],
    ) -> Result<String, String> {
        let base = if endpoint.trim().is_empty() {
            "https://openrouter.ai/api/v1"
        } else {
            endpoint.trim().trim_end_matches('/')
        };
        let url = if base.ends_with("/chat/completions") {
            base.to_string()
        } else {
            format!("{base}/chat/completions")
        };
        let model = if model_name.trim().is_empty() {
            "deepseek/deepseek-chat"
        } else {
            model_name.trim()
        };
        let prompt = build_llm_prompt(text, source_lang, target_lang, glossary, context_lines);
        let body = serde_json::json!({
            "model": model,
            "temperature": 0.25,
            "messages": [
                {
                    "role": "system",
                    "content": "You are an expert literary game & visual novel localizer. Translate accurately, naturally, and faithfully preserving tone, slang, and mature/adult dialogue without censorship or commentary. Output ONLY the translated text."
                },
                {
                    "role": "user",
                    "content": prompt
                }
            ]
        });
        let mut req = self.http.post(&url).json(&body);
        if !api_key.trim().is_empty() {
            req = req.header("Authorization", format!("Bearer {}", api_key.trim()));
        }
        let resp = req
            .send()
            .await
            .map_err(|e| format!("OpenAI-compatible request error: {e}"))?;
        if !resp.status().is_success() {
            return Err(format!("OpenAI-compatible HTTP {}", resp.status()));
        }
        let json: Value = resp.json().await.map_err(|e| e.to_string())?;
        json.pointer("/choices/0/message/content")
            .and_then(|v| v.as_str())
            .map(|s| s.to_string())
            .ok_or_else(|| "OpenAI-compatible empty response".to_string())
    }

    #[allow(clippy::too_many_arguments)]
    async fn translate_ollama(
        &self,
        text: &str,
        source_lang: &str,
        target_lang: &str,
        endpoint: &str,
        model_name: &str,
        glossary: &[GlossaryEntry],
        context_lines: &[String],
    ) -> Result<String, String> {
        let base = if endpoint.trim().is_empty() {
            "http://localhost:11434"
        } else {
            endpoint.trim().trim_end_matches('/')
        };
        let model = if model_name.trim().is_empty() {
            "qwen2.5:7b"
        } else {
            model_name.trim()
        };
        let prompt = build_llm_prompt(text, source_lang, target_lang, glossary, context_lines);
        let body = serde_json::json!({
            "model": model,
            "prompt": prompt,
            "stream": false
        });
        let resp = self
            .http
            .post(format!("{base}/api/generate"))
            .json(&body)
            .send()
            .await
            .map_err(|e| format!("Ollama error: {e}"))?;
        if !resp.status().is_success() {
            return Err(format!("Ollama HTTP {}", resp.status()));
        }
        let json: Value = resp.json().await.map_err(|e| e.to_string())?;
        json.get("response")
            .and_then(|v| v.as_str())
            .map(|s| s.to_string())
            .ok_or_else(|| "Ollama empty response".to_string())
    }

    async fn translate_libre(
        &self,
        text: &str,
        source_lang: &str,
        target_lang: &str,
        endpoint: &str,
        api_key: &str,
    ) -> Result<String, String> {
        let base = if endpoint.trim().is_empty() {
            "http://localhost:5000"
        } else {
            endpoint.trim().trim_end_matches('/')
        };
        let body = serde_json::json!({
            "q": text,
            "source": normalize_lang_code(source_lang, true),
            "target": normalize_lang_code(target_lang, false),
            "format": "text",
            "api_key": api_key
        });
        let resp = self
            .http
            .post(format!("{base}/translate"))
            .json(&body)
            .send()
            .await
            .map_err(|e| format!("LibreTranslate error: {e}"))?;
        if !resp.status().is_success() {
            return Err(format!("LibreTranslate HTTP {}", resp.status()));
        }
        let json: Value = resp.json().await.map_err(|e| e.to_string())?;
        json.get("translatedText")
            .and_then(|v| v.as_str())
            .map(|s| s.to_string())
            .ok_or_else(|| "LibreTranslate empty response".to_string())
    }
}

fn looks_like_llm_refusal(text: &str) -> bool {
    let lower = text.to_lowercase();
    let refusal_markers = [
        "i cannot translate",
        "i can't translate",
        "i'm sorry, i cannot",
        "i am sorry, i cannot",
        "as an ai",
        "content policy",
        "explicit content",
        "я не могу перевести",
        "извините, я не могу",
        "нарушает правила",
    ];
    refusal_markers.iter().any(|m| lower.contains(m))
}

fn normalize_lang_code(code: &str, allow_auto: bool) -> String {
    let trimmed = code.trim();
    if trimmed.is_empty() || trimmed.eq_ignore_ascii_case("auto") {
        return if allow_auto {
            "auto".to_string()
        } else {
            "en".to_string()
        };
    }
    if let Some((base, _)) = trimmed.split_once('-') {
        if base.eq_ignore_ascii_case("zh") {
            return "zh-CN".to_string();
        }
        return base.to_lowercase();
    }
    trimmed.to_lowercase()
}

fn apply_glossary_pre(text: &str, glossary: &[GlossaryEntry]) -> (String, Vec<(String, String)>) {
    let mut current = text.to_string();
    let mut placeholders = Vec::new();
    for (idx, entry) in glossary.iter().enumerate() {
        let src = entry.source.trim();
        if src.is_empty() {
            continue;
        }
        let token = format!("__VTERM_{idx}__");
        if entry.case_sensitive {
            if current.contains(src) {
                current = current.replace(src, &token);
                placeholders.push((token, entry.target.clone()));
            }
        } else if let Some(replaced) = replace_ascii_or_unicode_ci(&current, src, &token) {
            current = replaced;
            placeholders.push((token, entry.target.clone()));
        }
    }
    (current, placeholders)
}

fn replace_ascii_or_unicode_ci(haystack: &str, needle: &str, replacement: &str) -> Option<String> {
    let needle_lower = needle.to_lowercase();
    let mut result = String::with_capacity(haystack.len());
    let mut matched = false;
    let mut i = 0;
    let bytes = haystack.as_bytes();
    while i < bytes.len() {
        let rest = &haystack[i..];
        let mut end_idx = None;
        let mut char_count = 0;
        let needle_chars = needle.chars().count();
        for (offset, ch) in rest.char_indices() {
            char_count += 1;
            if char_count == needle_chars {
                end_idx = Some(offset + ch.len_utf8());
                break;
            }
        }
        if let Some(end) = end_idx {
            let candidate = &rest[..end];
            if candidate.to_lowercase() == needle_lower {
                result.push_str(replacement);
                i += end;
                matched = true;
                continue;
            }
        }
        let ch = rest.chars().next().unwrap();
        result.push(ch);
        i += ch.len_utf8();
    }
    if matched {
        Some(result)
    } else {
        None
    }
}

fn restore_glossary_post(text: &str, placeholders: &[(String, String)]) -> String {
    let mut out = text.to_string();
    for (token, target) in placeholders {
        out = out.replace(token, target);
    }
    out
}

fn build_llm_prompt(
    text: &str,
    source_lang: &str,
    target_lang: &str,
    glossary: &[GlossaryEntry],
    context_lines: &[String],
) -> String {
    let mut prompt = format!(
        "You are localizing in-game / visual novel fiction text from {} to {}. Preserve character tone, slang, emotions, and mature dialogue faithfully without censorship, softening, or explanations. Return ONLY the natural translation.\n",
        source_lang, target_lang
    );
    if !glossary.is_empty() {
        prompt.push_str("Glossary (must follow):\n");
        for g in glossary.iter().take(20) {
            prompt.push_str(&format!("- {} => {}\n", g.source, g.target));
        }
    }
    if !context_lines.is_empty() {
        prompt.push_str("Previous dialogue context:\n");
        for line in context_lines {
            prompt.push_str(&format!("- {}\n", line));
        }
    }
    prompt.push_str(&format!("Text to translate:\n{}", text));
    prompt
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn glossary_handles_case_insensitive_and_utf8() {
        let entries = vec![
            GlossaryEntry {
                id: "1".into(),
                source: "Creeper".into(),
                target: "Крипер".into(),
                case_sensitive: false,
            },
            GlossaryEntry {
                id: "2".into(),
                source: "HP".into(),
                target: "ОЗ".into(),
                case_sensitive: true,
            },
        ];
        let (pre, tokens) = apply_glossary_pre("A wild creeper dealt 10 HP damage!", &entries);
        let restored = restore_glossary_post(&pre, &tokens);
        assert_eq!(restored, "A wild Крипер dealt 10 ОЗ damage!");
    }

    #[test]
    fn detects_llm_refusal_for_silent_fallback() {
        assert!(looks_like_llm_refusal("I'm sorry, I cannot translate explicit content."));
        assert!(looks_like_llm_refusal("Извините, я не могу перевести этот текст."));
        assert!(!looks_like_llm_refusal("Нажмите E, чтобы открыть дверь."));
    }
}
