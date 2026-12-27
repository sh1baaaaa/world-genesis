# Genesis World

**English** | [Русский](README.ru.md)

An emergent 3D evolutionary simulation of planetary physics, closed-loop biochemistry, neurobiology, psychology, emergent language, and society. Built from scratch in **Rust** and **Bevy**, paired with a local neural translator via **Ollama (`qwen2.5:7b`)**.

## How the Simulation Works (Internal Mechanisms)

Unlike traditional life simulators that rely on scripted behavior trees (`if hungry -> eat`), every organism in **Genesis World** operates through a continuous bottom-up pipeline:

1. **Planetary & Environmental Layer (`src/planet.rs`, `src/chemistry.rs`)**
   * A 3D spherical world with procedural terrain, axial tilt (`23.5°`) generating seasonal cycles (Winter/Summer), day/night orbital lighting, and dynamic local weather (temperature, rain, lightning storms).
   * **Law of Mass Conservation:** 16 chemical elements (`C, H, O, N, P, S, Na, K, Ca, Mg, Fe, Zn, Cu, I, Cl, Si`) cycle between the ocean, soil, atmosphere, plants, and creatures. Photosynthesizing cells drive the Great Oxidation Event, building an ozone shield (`O3`) required for terrestrial colonization.

2. **Endocrine & Neurobiological Layer (`src/biology.rs`, `src/brain.rs`)**
   * **32 Hormones & Neurotransmitters:** Environmental stressors and internal needs dynamically alter hormone concentrations (*Melatonin* for sleep, *Thyroxine* for cold thermogenesis, *Erythropoietin* for high-altitude hypoxia, *Cortisol/Adrenaline* for stress, *Oxytocin/Dopamine/Anandamide* for bonding and reward, *Substance P* for pain).
   * **Recurrent Neural Network (`BrainNet`):** Takes 16 raw sensory and interoceptive inputs, updates a recurrent hidden state (short-term working memory), and outputs 5 continuous motor/behavioral signals. Synapses adapt during life via **Hebbian learning** (modulated by dietary Zinc `Zn`) and are inherited with mutations by offspring.
   * **Evolving Cognitive Dimensionality (`3D -> 64D`):** Across generations and insights, an organism's semantic perception expands from `3D` primal survival axes to `64D` abstract reasoning (`Sage`, `Philosopher`, `Transcendent Mind`).

3. **Memory, REM Sleep & Psychology Layer (`src/brain.rs`, `src/creatures.rs`)**
   * **Episodic Memory & Dreams:** Stores up to 500 life events. During nighttime sleep (`Melatonin > 0.65`), the brain runs offline consolidation, gradually heals emotional trauma, generates dreams (`Last Dream`), and triggers flashbacks when re-encountering past dangers.
   * **Psyche & Social Dynamics:** Heritable **Big Five** temperament traits drive **cognitive dissonance** and psychological defenses (*projection, sublimation, denial*), **social masks** (hiding fear or resentment behind politeness), reputation, family partnerships, mentorship, and oral tribal lore.

4. **Emergent Language & Synchronous Translator (`src/language.rs`, `src/translator.rs`, `src/avatar.rs`)**
   * **Phonemic Lexicon & Associative Graph:** Humanoids invent words from syllables, bind them to `N`-dimensional experiential vectors, link concepts into an associative graph, and converse with tribemates—passing words and rumors across generations.
   * **Grounded Neural Translation:** When you descend as an Avatar (`WASD`) and speak to a resident, **Ollama (`qwen2.5:7b`)** encodes your question into a semantic vector, triggering memory resonance and native word selection inside the humanoid's brain, and translates their grounded response without hallucinating external facts.

## Step-by-Step Setup & Launch

1. **Prerequisites:** Install **Rust** (`rustup.rs`) and **Ollama** (`ollama.com`).
2. **Start Local LLM Server (Optional):**
   ```bash
   ollama pull qwen2.5:7b
   ollama serve
   ```
3. **Build & Run in Release Mode:**
   ```bash
   cargo run --release
   ```

## Controls
* **Left Mouse Button (Hold & Drag):** Orbit camera around the planet.
* **Mouse Wheel:** Zoom in / out.
* **Right Mouse Button on an Organism:** Inspect personality, biochemistry, memory, dreams, and lexicon.
* **`+1000 Yrs`:** Multi-threaded parallel evolution jump by 1,000 virtual years.
* **`Descend as Avatar` (`WASD`):** Walk among tribes, perform miracles, and converse via LLM.
