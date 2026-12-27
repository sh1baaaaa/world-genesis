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
        let threshold = (0.65 + (state_vec.0.len() as f32).sqrt() * 0.14).clamp(0.65, 1.9);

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
        child
    }
}
