# Genesis World

**English** | [Русский](README.ru.md)

An emergent 3D evolutionary simulation of planetary physics, closed-loop biochemistry, neurobiology, predictive consciousness, recursive causal language, and society. Built from scratch in **Rust** and **Bevy**, paired with a local synchronous neural translator via **Ollama (`qwen2.5:7b`)**.

## Current Evolutionary Stage & True Autonomy

### Where Humanity Stands in the Simulation
After ~2,000–3,000 virtual years of evolution, terrestrial populations reach the cognitive and cultural level of **Upper Paleolithic *Homo sapiens***:
* **Cognitive Depth:** Minds evolve from `3D` survival instincts up to `32D–64D` abstract reasoning (`Philosopher` / `Transcendent Mind`) with predictive mental simulation, causal reasoning, self-reflection, and multi-generational oral legends.
* **Social Structure:** Tribes develop emergent leadership (`Chief`), specialization (*Hunter, Forager, Fire-Keeper, Scout*), family partnerships, mentorship, grief for departed kin, reputation, and multi-generational ancestral myths.
* **Technological Horizon:** Mastery of natural fire, torches, stone/stick tools, herbal medicine, and shelters (pre-metallurgy / pre-agriculture).

### Why This Is Not a Scripted Simulation (~85% Bottom-Up Autonomy)
* **Zero Behavioral Trees:** There are no hardcoded rules like `if hungry -> walk to tree`. Behavior emerges from the **Recurrent Neural Network (`BrainNet`)** driven by **32 hormones**, **Predictive Coding**, **Mental Time Travel**, and lifelong **Hebbian learning**.
* **Autonomous Causal Language & Memory Recall:** Words, associative links, causal graphs, and associative memory chains run 100% locally in Rust without any LLM involvement.
* **Strict Role of the LLM (`qwen2.5:7b`):** The local LLM never drives creature AI or invents events—it acts purely as a synchronous translator converting the resident's real hormonal state, associative memory chain, causal words, and biography into natural human speech.

## How the Simulation Works (Internal Mechanisms)

Unlike traditional life simulators that rely on scripted behavior trees (`if hungry -> eat`), every organism in **Genesis World** operates through a continuous bottom-up pipeline:

1. **Planetary & Environmental Layer (`src/planet.rs`, `src/chemistry.rs`)**
   * A 3D spherical world with procedural terrain, axial tilt (`23.5°`) generating seasonal cycles (Winter/Summer), day/night orbital lighting, and dynamic local weather (temperature, rain, lightning storms).
   * **Law of Mass Conservation:** 16 chemical elements (`C, H, O, N, P, S, Na, K, Ca, Mg, Fe, Zn, Cu, I, Cl, Si`) cycle between the ocean, soil, atmosphere, plants, and creatures. Photosynthesizing cells drive the Great Oxidation Event, building an ozone shield (`O3`) required for terrestrial colonization.

2. **Body Thermodynamics & Endocrine Neurobiology (`src/biology.rs`, `src/creatures.rs`)**
   * **Real Thermoregulation & Hydration:** Body temperature (`Body Temp`) is computed dynamically from metabolic heat, muscle exertion, thyroxine thermogenesis, and campfire radiation minus convective cooling and rain wetness—driving real hypothermia, heat stress, and dehydration.
   * **32 Hormones & Neurotransmitters:** Melatonin (circadian sleep), thyroxine (cold adaptation), erythropoietin (high-altitude hypoxia), cortisol/adrenaline (stress), oxytocin/dopamine/anandamide (bonding & reward), acetylcholine (attention), dynorphin (grief), and substance P (pain).
   * **Recurrent Neural Network (`BrainNet`):** Takes 16 sensory and interoceptive inputs, updates a recurrent hidden working memory, and outputs 5 continuous motor/behavioral signals with lifelong Hebbian learning (modulated by Zinc `Zn`).

3. **Predictive Consciousness, Hippocampus & Psychology (`src/brain.rs`)**
   * **Predictive Coding & Mental Time Travel:** The brain continuously predicts next-step sensory inputs (`w_pred`), computes **Prediction Error** (triggering acetylcholine attention spikes and epistemic doubt), and simulates **3-step future rollouts** (`Mental Horizon`) to anticipate pain or scarcity.
   * **Global Workspace & Internal Debate:** Four cognitive subsystems (*Body Interoception*, *Threat*, *Social Resonance*, *Epistemic Surprise*) compete for `Conscious Focus`, while the prefrontal cortex battles limbic impulses (`Willpower` / inhibitory control) alongside an evolving `Self-Model` and `Looking-Glass Self` esteem.
   * **Hippocampal Memory, REM Sleep & Grief:** Stores up to 500 life events, spatial `Place Cells`, and permanent memories of `Departed Loved Ones`. During nighttime sleep, offline consolidation heals trauma and generates dreams (`Last Dream`). Recall works via **associative spreading activation** across the memory graph.
   * **Psyche & Social Dynamics:** Heritable **Big Five** temperament traits drive **cognitive dissonance** and psychological defenses (*projection, sublimation, denial*), **social masks**, reputation, family partnerships, mentorship, and multi-generational ancestral legends.

4. **Causal Grammar & Synchronous Translator (`src/language.rs`, `src/translator.rs`, `src/avatar.rs`)**
   * **Recursive Theta-Role Syntax & Causal Graph:** Humanoids build directed cause-and-effect graphs (`Cause => Effect`), synthesize second-order philosophical `Abstract Concepts`, and construct complex multi-clause utterances using causal connectors (`кха-ти` = *because*, `та-ру` = *leads to*).
   * **Grounded Neural Translation:** When you descend as an Avatar (`WASD`) and speak to a resident, **Ollama (`qwen2.5:7b`)** encodes your question into a semantic vector, triggering associative memory recall and native causal speech inside the humanoid's brain before translating it without hallucinating external facts.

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
* **Right Mouse Button on an Organism:** Inspect personality, body physics, predictive focus, internal debate, memory chains, dreams, and lexicon.
* **`+1000 Yrs`:** Multi-threaded parallel evolution jump by 1,000 virtual years.
* **`Descend as Avatar` (`WASD`):** Walk among tribes, perform miracles, and converse via LLM.
