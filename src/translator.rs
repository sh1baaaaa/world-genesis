use crate::creatures::Creature;
use crate::language::MeaningVector;
use bevy::prelude::*;
use serde::{Deserialize, Serialize};
use std::sync::mpsc::{channel, Receiver};
use std::sync::Mutex;
use std::thread;

#[derive(Serialize)]
struct OllamaRequest { model: String, prompt: String, stream: bool }

#[derive(Deserialize)]
struct OllamaResponse { response: String }

pub enum TranslationResult {
    NativeToRussian { creature_id: u64, russian_text: String },
    AvatarToNative {
        speaker_id: Option<u64>,
        user_msg: String,
        native_phrase: String,
        meaning: MeaningVector,
        reply_ru: String,
        rumor_summary: String,
        emotional_shift: (f32, f32, f32),
    },
}

#[derive(Resource, Default)]
pub struct TranslatorState {
    pub input_text: String,
    pub last_translated_creature_id: Option<u64>,
    pub last_russian_translation: String,
    pub last_avatar_reply: String,
    pub is_busy: bool,
    pub rx: Option<Mutex<Receiver<TranslationResult>>>,
}

fn clean_cyrillic(raw: &str) -> String {
    raw.trim()
        .chars()
        .filter(|&c| c.is_ascii() || (c >= 'А' && c <= 'я') || c == 'Ё' || c == 'ё' || c == '«' || c == '»' || c == '—')
        .collect()
}

impl TranslatorState {
    pub fn request_translate_resident(&mut self, cr: &Creature, temp: f32, rain: f32, season: String) {
        if self.is_busy { return; }
        self.is_busy = true;
        self.last_translated_creature_id = Some(cr.id);
        self.last_russian_translation = format!("Считываю поток мыслей {}...", cr.self_name);
        let (tx, rx) = channel();
        self.rx = Some(Mutex::new(rx));

        let id = cr.id;
        let native_sent = if cr.last_spoken_word.is_empty() { format!("{} ...", cr.self_name) } else { cr.last_spoken_word.clone() };
        let gloss = if cr.last_spoken_meaning.is_empty() { cr.brain.inner_monologue.clone() } else { cr.last_spoken_meaning.clone() };
        let bio = cr.brain.autobiography(&cr.self_name, cr.age_years, &cr.endo);
        let emo = cr.endo.emotions(0.3);
        let past = cr.brain.recalled_past.clone();
        let rumors = cr.heard_rumors.join("; ");
        let flashback = cr.brain.active_flashback.clone().unwrap_or_default();

        let prompt = format!(
            "Ты — синхронный переводчик сознания древнего человека {}. Он произнёс: '{}'.\n\
             Смысл слов в его мозге: [{}].\n\
             Контекст: {}, сезон {}, {:.1} C, дождь {:.0}%, память: {}, флешбэк: {}, услышанные вести: [{}], чувства: Любовь {:.2}, Гнев {:.2}, Скорбь {:.2}, Любопытство {:.2}, Благоговение {:.2}.\n\
             Переведи его реплику и мысль на живой русский от первого лица (1-2 предложения), без комментариев переводчика.",
            cr.self_name, native_sent, gloss, bio, season, temp, rain * 100.0, past, flashback, rumors, emo.love, emo.anger, emo.grief, emo.curiosity, emo.awe
        );

        thread::spawn(move || {
            let client = reqwest::blocking::Client::builder().timeout(std::time::Duration::from_secs(35)).build().ok();
            let mut translated = None;
            if let Some(c) = client {
                let req = OllamaRequest { model: "qwen2.5:7b".into(), prompt, stream: false };
                if let Ok(resp) = c.post("http://localhost:11434/api/generate").json(&req).send() {
                    if let Ok(parsed) = resp.json::<OllamaResponse>() {
                        let txt = clean_cyrillic(&parsed.response);
                        if !txt.is_empty() { translated = Some(txt); }
                    }
                }
            }
            let final_text = translated.unwrap_or_else(|| format!("«{}» -> [{}]", native_sent, gloss));
            let _ = tx.send(TranslationResult::NativeToRussian { creature_id: id, russian_text: final_text });
        });
    }

    pub fn request_avatar_speak(&mut self, russian_input: String, resident: Option<&Creature>, all_creatures: &[Creature], temp: f32, season: String) {
        if self.is_busy || russian_input.trim().is_empty() { return; }
        self.is_busy = true;
        let who = resident.map(|c| format!("{} ({:.0} л.)", c.self_name, c.age_years)).unwrap_or_else(|| "племени".into());
        self.last_avatar_reply = format!("{} осмысляет твои слова...", who);
        let (tx, rx) = channel();
        self.rx = Some(Mutex::new(rx));

        let sp_id = resident.map(|c| c.id);
        let tribe_num = resident.map(|c| c.tribe_id).unwrap_or(1);
        let name = resident.map(|c| c.self_name.clone()).unwrap_or_else(|| "Старейшина".into());
        let age = resident.map(|c| c.age_years).unwrap_or(25.0);
        let bio = resident.map(|c| c.brain.autobiography(&c.self_name, c.age_years, &c.endo)).unwrap_or_default();
        let stage = resident.map(|c| c.brain.mind_stage().to_string()).unwrap_or_else(|| "Early Human".into());
        let emo = resident.map(|c| c.endo.emotions(0.3)).unwrap_or_default();
        let flashback = resident.and_then(|c| c.brain.active_flashback.clone()).unwrap_or_else(|| "нет".into());
        let dream = resident.map(|c| c.brain.last_dream.clone()).filter(|s| !s.is_empty()).unwrap_or_else(|| "не помнит".into());
        let defense = resident.map(|c| c.brain.defense_state().to_string()).unwrap_or_default();
        let mask = resident.map(|c| c.social_mask().to_string()).unwrap_or_default();
        let self_model = resident.map(|c| c.brain.self_model_state.clone()).unwrap_or_default();
        let focus = resident.map(|c| c.brain.conscious_focus.clone()).unwrap_or_default();
        let body_phys = resident.map(|c| format!("T тела: {:.1} C, вода: {:.0}%", c.body_temp_c, c.hydration * 100.0)).unwrap_or_default();
        let debate = resident.map(|c| c.brain.internal_debate.clone()).unwrap_or_default();
        let horizon = resident.map(|c| c.brain.future_simulation.clone()).unwrap_or_default();
        let doubt = resident.map(|c| c.brain.epistemic_doubt).unwrap_or(0.0);
        let esteem_fatigue = resident.map(|c| format!("Самооценка: {:.0}%, усталость мозга: {:.0}%, изучено мест: {}", c.brain.self_esteem * 100.0, c.brain.mental_fatigue * 100.0, c.brain.place_cells.len())).unwrap_or_default();
        let abstractions = resident.map(|c| {
            c.lexicon.abstract_concepts.iter().map(|(cat, w)| format!("{}='{}'", cat, w)).collect::<Vec<_>>().join(", ")
        }).unwrap_or_default();
        let mut cr_clone = resident.cloned();

        let family_fact = if let Some(cr) = resident {
            let p_str = if let Some(pid) = cr.parent_id {
                if let Some(p_alive) = all_creatures.iter().find(|x| x.id == pid) { format!("Родитель {} жив.", p_alive.self_name) }
                else { format!("Родитель {} умер.", cr.parent_name) }
            } else { "Первое поколение из океана.".into() };
            let partner_str = if let Some(part_id) = cr.partner_id {
                if all_creatures.iter().any(|x| x.id == part_id) { format!("Семья/партнёр: {} (рядом в племени).", cr.partner_name) }
                else { format!("Бывший партнёр {} погиб.", cr.partner_name) }
            } else { "Своей пары пока нет.".into() };
            format!("{} {}", p_str, partner_str)
        } else { String::new() };

        let chief_fact = if let Some(cr) = resident {
            if let Some(chief) = all_creatures.iter().filter(|x| x.tribe_id == cr.tribe_id).max_by_key(|x| x.brain.social_trust.len()) {
                if chief.id == cr.id { "Ты сам вождь племени.".into() } else { format!("Вождь племени: {}.", chief.self_name) }
            } else { String::new() }
        } else { String::new() };

        let social_fact = if let Some(cr) = resident {
            let friends: Vec<String> = cr.brain.social_trust.iter()
                .filter(|(_, &t)| t > 0.4)
                .filter_map(|(fid, _)| all_creatures.iter().find(|x| x.id == *fid).map(|f| f.self_name.clone()))
                .take(5).collect();
            let rivals: Vec<String> = cr.brain.social_trust.iter()
                .filter(|(_, &t)| t < -0.35)
                .filter_map(|(rid, _)| all_creatures.iter().find(|x| x.id == *rid).map(|r| r.self_name.clone()))
                .take(4).collect();
            format!("Живые друзья: [{}]. Умершие близкие (о которых ты скорбишь): [{}]. Обидчики/враги: [{}].", friends.join(", "), cr.brain.departed_kin.join("; "), rivals.join(", "))
        } else { String::new() };

        let history_fact = resident.map(|c| c.dialogue_history.join("\n")).unwrap_or_default();
        let rumors_fact = resident.map(|c| c.heard_rumors.join("\n")).unwrap_or_default();
        let user_msg_clone = russian_input.clone();

        thread::spawn(move || {
            let client = reqwest::blocking::Client::builder().timeout(std::time::Duration::from_secs(35)).build().ok();

            let mut query_axes = vec![0.0, 0.0, 0.5, 0.0, 0.5, 0.2, 0.0, 0.0, 0.0, 0.0, 0.0, 0.5];
            if let Some(ref c) = client {
                let parse_prompt = format!(
                    "Оцени смысл фразы '{}' по 12 шкалам от -1.0 до 1.0: \
                     [0:пища, 1:угроза, 2:близость/социум, 3:тепло/холод, 4:тайна/небо, 5:действие, 6:время, 7:орудия, 8:красота, 9:смерть, 10:честь, 11:личность]. \
                     Выведи ТОЛЬКО 12 чисел через запятую.",
                    russian_input
                );
                let req = OllamaRequest { model: "qwen2.5:7b".into(), prompt: parse_prompt, stream: false };
                if let Ok(resp) = c.post("http://localhost:11434/api/generate").json(&req).send() {
                    if let Ok(parsed) = resp.json::<OllamaResponse>() {
                        let nums: Vec<f32> = parsed.response.split(',')
                            .filter_map(|s| s.trim().trim_matches(|ch| ch == '[' || ch == ']').parse::<f32>().ok())
                            .map(|v| v.clamp(-1.0, 1.0))
                            .collect();
                        if nums.len() >= 6 {
                            for (i, val) in nums.into_iter().take(12).enumerate() { query_axes[i] = val; }
                        }
                    }
                }
            }
            let query_vec = MeaningVector(query_axes.clone());

            let (native_reply, native_gloss, resonant_memory, known_concepts) = if let Some(ref mut cr) = cr_clone {
                let mut rng = rand::thread_rng();
                let state_vec = cr.last_spoken_vec.clone().unwrap_or_else(|| MeaningVector(vec![0.2, 0.0, 0.6, 0.0, 0.4, 0.2]));
                let (sent, gl) = cr.lexicon.compose_causal_thought(Some(&query_vec), &state_vec, &cr.self_name, cr.tribe_id, &cr.brain.conscious_focus, &mut rng);
                let chain = cr.brain.recall_associative_chain(&query_vec, cr.age_years, 6);
                let best_mem = if chain.is_empty() { cr.brain.recalled_past.clone() } else { chain.join(" -> ") };
                let concepts: Vec<String> = cr.lexicon.entries.iter().take(20).map(|e| format!("{}={}", e.word, e.meaning.describe())).collect();
                (sent, gl, best_mem, concepts.join(", "))
            } else {
                ("Кхар-зо".into(), "Я -> приветствую".into(), String::new(), String::new())
            };

let mut reply = None;
let mut rumor_summary = format!("{} говорил с Небесным о: {}", name, russian_input);
if let Some(ref c) = client {
let prompt = format!(
"Ты — живой переводчик диалога между Небесным странником и древним человеком по имени {}.\n
Вопрос странника: '{}'.\n
Ответная фраза человека на его языке: '{}' (смысл: [{}]).\n
Ассоциативная цепочка воспоминаний, всплывшая в гиппокампе в ответ на вопрос: [{}]. Активный флешбэк: {}. Последний сон: {}. Защита: {}. Маска: {}. Модель Я: {}. Фокус: {}. Тело: {}. Спор: {}. Горизонт: {}. Сомнение: {:.2}. Мета-понятия: [{}]. Психика: {}. Номер племени: #{}.\n
Реальность жизни: возраст {:.0} л., {}, уровень ума: {}, {}, {}, {}, сезон {}, {:.1} C.\n
Чувства: Любовь {:.2}, Скорбь {:.2}, Любопытство {:.2}, Гнев {:.2}, Благоговение {:.2}.\n
Словарный запас мира: [{}].\n
История его личных бесед:\n{}\n
Вести и слухи, услышанные от племени:\n{}\n\n
Выдай ответ СТРОГО в две строки:\n
РЕЧЬ: <живой ответ {} от первого лица (1-2 предложения), учитывая его характер, семью, обидчиков и услышанные вести>\n
ВЕСТЬ: <1 короткое предложение от третьего лица, что именно {} понял из этой встречи и пойдёт рассказывать племени>",
name, russian_input, native_reply, native_gloss, resonant_memory, flashback, dream, defense, mask, self_model, focus, body_phys, debate, horizon, doubt, abstractions, esteem_fatigue, tribe_num,
age, bio, stage, family_fact, chief_fact, social_fact, season, temp,
emo.love, emo.grief, emo.curiosity, emo.anger, emo.awe,
known_concepts, history_fact, rumors_fact, name, name
);
let req = OllamaRequest { model: "qwen2.5:7b".into(), prompt, stream: false };
if let Ok(resp) = c.post("http://localhost:11434/api/generate").json(&req).send() {
if let Ok(parsed) = resp.json::<OllamaResponse>() {
let cleaned = clean_cyrillic(&parsed.response);
let mut speech_part = cleaned.clone();
for line in cleaned.lines() {
if let Some(s) = line.strip_prefix("РЕЧЬ:") {
speech_part = s.trim().to_string();
} else if let Some(r) = line.strip_prefix("ВЕСТЬ:") {
rumor_summary = r.trim().to_string();
}
}
if !speech_part.is_empty() {
reply = Some(format!("[{}] -> «{}»", native_reply, speech_part));
}
}
}
}
let dop_delta = (query_axes[0].max(0.0) + query_axes[4].max(0.0)) * 0.35;
let oxy_delta = query_axes[2].max(0.0) * 0.45;
let cort_delta = query_axes[1] * 0.45;
let reply_ru = reply.unwrap_or_else(|| format!("[{}] -> «{}»", native_reply, native_gloss));
let _ = tx.send(TranslationResult::AvatarToNative {
speaker_id: sp_id,
user_msg: user_msg_clone,
native_phrase: native_reply,
meaning: query_vec,
reply_ru,
rumor_summary,
emotional_shift: (dop_delta, oxy_delta, cort_delta),
});
});
}
}
