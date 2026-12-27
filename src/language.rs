use rand::Rng;
use std::collections::HashMap;

#[derive(Clone, Debug, PartialEq)]
pub struct MeaningVector(pub Vec<f32>);

impl MeaningVector {
    pub fn distance(&self, other: &Self) -> f32 {
        let max_len = self.0.len().max(other.0.len());
        let mut sum = 0.0;
        for i in 0..max_len {
            let a = self.0.get(i).copied().unwrap_or(0.0);
            let b = other.0.get(i).copied().unwrap_or(0.0);
            let d = a - b;
            sum += d * d;
        }
        sum.sqrt()
    }

    pub fn describe(&self) -> String {
        let dims = self.0.len();
        let get = |idx: usize| self.0.get(idx).copied().unwrap_or(0.0);
        let mut tags = Vec::new();
        if get(0) > 0.45 { tags.push("пища"); }
        if get(1) > 0.45 { tags.push("угроза"); }
        if get(2) > 0.45 { tags.push("племя"); }
        if get(3) > 0.55 { tags.push("огонь/тепло"); } else if get(3) < -0.45 { tags.push("холод"); }
        if get(4) > 0.45 { tags.push("тайна/небо"); }
        if get(5) > 0.45 { tags.push("действие/путь"); }
        if get(6) > 0.5 { tags.push("время"); }
        if get(7) > 0.5 { tags.push("орудие"); }
        if get(8) > 0.5 { tags.push("звёзды/красота"); }
        if get(9) > 0.45 { tags.push("смерть/предки"); }
        if get(10) > 0.55 { tags.push("честь/долг"); }
        if get(11) > 0.55 { tags.push("Я/личность"); }
        if dims > 12 {
            let mut abs_sum = 0.0;
            for i in 12..dims { abs_sum += get(i).abs(); }
            if abs_sum / (dims - 12) as f32 > 0.35 { tags.push("бытие/смысл"); }
        }
        if tags.is_empty() { format!("ощущение({}D)", dims) } else { tags.into_iter().take(2).collect::<Vec<_>>().join("+") }
    }
}

#[derive(Clone, Debug)]
pub struct LexiconEntry {
    pub word: String,
    pub meaning: MeaningVector,
    pub confidence: f32,
    pub uses: u32,
}

const CONSONANTS: &[char] = &['к', 'т', 'п', 'м', 'н', 'р', 'л', 'с', 'з', 'ш', 'х', 'в', 'г', 'д', 'б', 'ч'];
const VOWELS: &[char] = &['а', 'о', 'у', 'э', 'и', 'ы'];

#[derive(Clone, Debug, Default)]
pub struct Lexicon {
    pub entries: Vec<LexiconEntry>,
    pub associations: HashMap<(String, String), f32>,
    pub causal_links: HashMap<(String, String), f32>,
    pub abstract_concepts: Vec<(String, String)>,
}

impl Lexicon {
    pub fn invent_word(tribe_id: u32, rng: &mut impl Rng) -> String {
        let parts = rng.gen_range(2..=3);
        let mut raw = String::new();
        for p in 0..parts {
            let c1 = if rng.gen_bool(0.4) {
                CONSONANTS[(tribe_id as usize * 3 + rng.gen_range(0..6)) % CONSONANTS.len()]
            } else {
                CONSONANTS[rng.gen_range(0..CONSONANTS.len())]
            };
            let v = VOWELS[rng.gen_range(0..VOWELS.len())];
            let c2 = CONSONANTS[rng.gen_range(0..CONSONANTS.len())];
            match rng.gen_range(0..4) {
                0 => { raw.push(c1); raw.push(v); }
                1 => { raw.push(c1); raw.push(v); raw.push(c2); }
                2 => { raw.push(v); raw.push(c1); }
                _ => { raw.push(c1); raw.push('р'); raw.push(v); }
            }
            if p + 1 < parts && rng.gen_bool(0.35) { raw.push('-'); }
        }
        let mut chars = raw.chars();
        let mut res = String::new();
        if let Some(first) = chars.next() {
            res.extend(first.to_uppercase());
            res.push_str(chars.as_str());
        }
        res
    }

    pub fn link_words(&mut self, w1: &str, w2: &str, strength: f32) {
        if w1 == w2 || w1.is_empty() || w2.is_empty() { return; }
        let key = if w1 < w2 { (w1.to_string(), w2.to_string()) } else { (w2.to_string(), w1.to_string()) };
        let val = self.associations.entry(key).or_insert(0.0);
        *val = (*val + strength).clamp(0.0, 1.0);
    }

    pub fn best_associated_word(&self, seed_word: &str) -> Option<String> {
        self.associations.iter()
            .filter(|((a, b), _)| a == seed_word || b == seed_word)
            .max_by(|x, y| x.1.partial_cmp(y.1).unwrap_or(std::cmp::Ordering::Equal))
            .map(|((a, b), _)| if a == seed_word { b.clone() } else { a.clone() })
    }

    pub fn find_closest(&self, target: &MeaningVector) -> Option<(usize, f32)> {
        let mut best = None;
        let mut best_d = 999.0_f32;
        for (i, e) in self.entries.iter().enumerate() {
            let d = e.meaning.distance(target);
            if d < best_d { best_d = d; best = Some((i, d)); }
        }
        best
    }

    pub fn record_causality(&mut self, cause_word: &str, effect_word: &str, strength: f32) {
        if cause_word == effect_word || cause_word.is_empty() || effect_word.is_empty() { return; }
        let key = (cause_word.to_string(), effect_word.to_string());
        let val = self.causal_links.entry(key).or_insert(0.0);
        *val = (*val + strength).clamp(0.0, 1.0);
    }

    pub fn find_cause_for(&self, effect_word: &str) -> Option<(String, f32)> {
        self.causal_links.iter()
            .filter(|((_, eff), _)| eff == effect_word)
            .max_by(|a, b| a.1.partial_cmp(b.1).unwrap_or(std::cmp::Ordering::Equal))
            .map(|((cause, _), &w)| (cause.clone(), w))
    }

    pub fn find_effect_of(&self, cause_word: &str) -> Option<(String, f32)> {
        self.causal_links.iter()
            .filter(|((cause, _), _)| cause == cause_word)
            .max_by(|a, b| a.1.partial_cmp(b.1).unwrap_or(std::cmp::Ordering::Equal))
            .map(|((_, eff), &w)| (eff.clone(), w))
    }

    // Сложный синтаксический синтез с тета-ролями: [Агент] + [Предикат/Объект] + [КАУЗАЛЬНЫЙ МАРКЕР] + [Причина/Следствие]
    pub fn synthesize_abstractions(&mut self, cognitive_dims: usize, tribe_id: u32, rng: &mut impl Rng) {
        if cognitive_dims < 10 || self.entries.len() < 8 { return; }
        // Обобщаем кластеры конкретных переживаний в философские категории второго порядка
        let categories = [
            ("Свет/Жизнь (тепло+пища+радость)", 0, 3, true),
            ("Тьма/Испытание (угроза+холод+боль)", 1, 3, false),
            ("Единство/Мы (племя+любовь+долг)", 2, 10, true),
            ("Тайна/Вечность (небо+время+звёзды)", 4, 8, true),
        ];
        for (cat_label, axis_a, axis_b, positive) in categories {
            if self.abstract_concepts.iter().any(|(lbl, _)| lbl == cat_label) { continue; }
            let matching: Vec<&LexiconEntry> = self.entries.iter().filter(|e| {
                let va = e.meaning.0.get(axis_a).copied().unwrap_or(0.0);
                let vb = e.meaning.0.get(axis_b).copied().unwrap_or(0.0);
                if positive { va > 0.35 || vb > 0.35 } else { va > 0.35 || vb < -0.35 }
            }).collect();

            if matching.len() >= 2 && self.abstract_concepts.len() < 8 {
                let meta_word = Self::invent_word(tribe_id, rng);
                self.abstract_concepts.push((cat_label.to_string(), meta_word));
            }
        }
    }

    pub fn compose_causal_thought(
        &mut self,
        prev_vec: Option<&MeaningVector>,
        curr_vec: &MeaningVector,
        self_name: &str,
        tribe_id: u32,
        focus_tag: &str,
        rng: &mut impl Rng,
    ) -> (String, String) {
        let (base_sent, base_gloss) = self.compose_sentence(curr_vec, self_name, tribe_id, rng);
        let words: Vec<&str> = base_sent.split_whitespace().collect();
        let core_word = words.get(1).copied().unwrap_or("").to_string();

        // Если было предшествующее переживание, связываем его как причину текущего состояния
        if let Some(p_vec) = prev_vec {
            if p_vec.distance(curr_vec) > 0.15 {
                if let Some((p_idx, _)) = self.find_closest(p_vec) {
                    let prev_word = self.entries[p_idx].word.clone();
                    self.record_causality(&prev_word, &core_word, 0.22);
                }
            }
        }

        // Проверяем, есть ли в каузальном графе известная причина или ожидаемое следствие для текущего фокуса
        if let Some((cause_w, w_str)) = self.find_cause_for(&core_word) {
            if w_str > 0.12 && cause_w != core_word {
                let c_desc = self.entries.iter().find(|e| e.word == cause_w).map(|e| e.meaning.describe()).unwrap_or_else(|| "опыт".into());
                let connector = "кха-ти"; // Синтаксический маркер причины («потому что»)
                let complex_native = format!("{} {} {}", base_sent, connector, cause_w);
                let complex_gloss = format!("Фокус[{}]: {} => ПОТОМУ-ЧТО {}[{}]", focus_tag, base_gloss, cause_w, c_desc);
                return (complex_native, complex_gloss);
            }
        }

        if let Some((eff_w, w_str)) = self.find_effect_of(&core_word) {
            if w_str > 0.12 && eff_w != core_word {
                let e_desc = self.entries.iter().find(|e| e.word == eff_w).map(|e| e.meaning.describe()).unwrap_or_else(|| "цель".into());
                let connector = "та-ру"; // Синтаксический маркер цели/следствия («чтобы / ведёт к»)
                let complex_native = format!("{} {} {}", base_sent, connector, eff_w);
                let complex_gloss = format!("Фокус[{}]: {} => ВЕДЁТ-К {}[{}]", focus_tag, base_gloss, eff_w, e_desc);
                return (complex_native, complex_gloss);
            }
        }

        (base_sent, format!("Фокус[{}]: {}", focus_tag, base_gloss))
    }

    pub fn respond_to_query(&mut self, query_vec: &MeaningVector, self_state: &MeaningVector, self_name: &str, tribe_id: u32, rng: &mut impl Rng) -> (String, String) {
        let max_len = query_vec.0.len().max(self_state.0.len());
        let mut combined = Vec::with_capacity(max_len);
        for i in 0..max_len {
            let q = query_vec.0.get(i).copied().unwrap_or(0.0);
            let s = self_state.0.get(i).copied().unwrap_or(0.0);
            combined.push((q * 0.65 + s * 0.35).clamp(-1.0, 1.0));
        }
        let target = MeaningVector(combined);
        self.compose_sentence(&target, self_name, tribe_id, rng)
    }

    pub fn compose_sentence(&mut self, state_vec: &MeaningVector, self_name: &str, tribe_id: u32, rng: &mut impl Rng) -> (String, String) {
        let max_vocab = 40 + state_vec.0.len() * 8;
        let threshold = (0.35 + (state_vec.0.len() as f32).sqrt() * 0.08).clamp(0.35, 1.2);

        let core_word = if let Some((idx, d)) = self.find_closest(state_vec) {
            if d < threshold {
                self.entries[idx].uses += 1;
                self.entries[idx].word.clone()
            } else if self.entries.len() < max_vocab {
                let w = Self::invent_word(tribe_id, rng);
                self.entries.push(LexiconEntry { word: w.clone(), meaning: state_vec.clone(), confidence: 0.7, uses: 1 });
                w
            } else {
                self.entries[idx].word.clone()
            }
        } else {
            let w = Self::invent_word(tribe_id, rng);
            self.entries.push(LexiconEntry { word: w.clone(), meaning: state_vec.clone(), confidence: 0.7, uses: 1 });
            w
        };

        let assoc_word = self.best_associated_word(&core_word).unwrap_or_else(|| {
            if self.entries.len() > 1 {
                self.entries[rng.gen_range(0..self.entries.len())].word.clone()
            } else { String::new() }
        });

        let mut native_parts = vec![self_name.to_string(), core_word.clone()];
        let mut gloss_parts = vec![format!("Я({})", self_name), format!("{}[{}]", core_word, state_vec.describe())];

        if !assoc_word.is_empty() && assoc_word != core_word {
            self.link_words(&core_word, &assoc_word, 0.15);
            let desc2 = self.entries.iter().find(|e| e.word == assoc_word).map(|e| e.meaning.describe()).unwrap_or_default();
            native_parts.push(assoc_word.clone());
            gloss_parts.push(format!("{}[{}]", assoc_word, desc2));
        }

        (native_parts.join(" "), gloss_parts.join(" -> "))
    }

    pub fn hear_sentence(&mut self, sentence: &str, speaker_vec: &MeaningVector, listener_vec: &MeaningVector, plasticity: f32) {
        let words: Vec<&str> = sentence.split_whitespace().skip(1).collect();
        let max_vocab = 40 + listener_vec.0.len() * 8;
        for (idx, &w) in words.iter().enumerate() {
            if w.len() < 2 { continue; }
            if let Some(entry) = self.entries.iter_mut().find(|e| e.word == w) {
                entry.confidence = (entry.confidence + 0.15 * plasticity).min(1.0);
                let dims = entry.meaning.0.len().min(speaker_vec.0.len());
                for i in 0..dims {
                    entry.meaning.0[i] = entry.meaning.0[i] * 0.8 + speaker_vec.0[i] * 0.2;
                }
            } else if self.entries.len() < max_vocab && speaker_vec.distance(listener_vec) < 1.8 {
                self.entries.push(LexiconEntry {
                    word: w.to_string(),
                    meaning: speaker_vec.clone(),
                    confidence: 0.55,
                    uses: 1,
                });
            }
            if idx > 0 { self.link_words(words[idx - 1], w, 0.25 * plasticity); }
        }
    }

    pub fn inherit_partial(&self, rng: &mut impl Rng) -> Self {
        let mut child = Self::default();
        for e in &self.entries {
            if rng.gen_bool(0.75) {
                child.entries.push(LexiconEntry {
                    word: e.word.clone(),
                    meaning: e.meaning.clone(),
                    confidence: 0.55,
                    uses: 0,
                });
            }
        }
        child.associations = self.associations.clone();
        child.causal_links = self.causal_links.clone();
        child.abstract_concepts = self.abstract_concepts.clone();
        child
    }
}
