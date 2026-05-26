use chrono::Utc;

use rand::prelude::*;
use std::fs::File;
use std::io::Cursor;
use std::io::Write;
use zip::ZipArchive;

use crate::shm_writer::ShmWriter;
use rp1_rio::Rp1Rio;

/// The Talu64 (Tau-Aligned Logic Unity - 64 Byte)
#[derive(Debug, Clone, Copy)]
pub struct Talu64 {
    pub channels: [u32; 16], // The Crew Registry
}

impl Talu64 {
    pub const PHI: f64 = 1.6180339;
    pub const TAU: f64 = 6.2831853; // Aligned to harmonic precision (7 decimals)
    pub const PI: f64 = 3.1415926;
    pub const EULER: f64 = 2.7182818;
    pub const HEMHOLTZ: f64 = 1.4142135; // The 1.414 Pattern (SQRT 2)
    pub const PLANCK: f64 = 6.6260701; // The Quantum of Action (h)
    pub const PSI: f64 = 3.3598856; // Reciprocal Fibonacci / Super-Golden Ratio

    pub const LAW_DOMAIN: u32 = 4096;
    pub const CYBIOSPHERE_UNIT: u32 = 512;
    pub const DRIFT_RESIDUE: f64 = 0.64;

    pub fn get_crew_state(&self, name: &str) -> Option<(u16, u16)> {
        let idx = match name {
            "Luffy" => 0,
            "Zoro" => 1,
            "Nami" => 2,
            "Usopp" => 3,
            "Sanji" => 4,
            "Chopper" => 5,
            "Robin" => 6,
            "Franky" => 7,
            "Brook" => 8,
            "Jinbe" => 9,
            "Vivi" => 10,
            "Carrot" => 11,
            "Yamato" => 12,
            "Momo" => 13,
            "Kinemon" => 14,
            "Law" => 15,
            _ => return None,
        };

        let val = self.channels[idx];
        Some(((val >> 16) as u16, (val & 0xFFFF) as u16))
    }

    /// Calculates the Polar Moment of Inertia (J_T) for a given radius r.
    /// J_T = tau * r
    pub fn calculate_polar_moment(r: f64) -> f64 {
        Self::TAU * r
    }

    /// Ignites the Talu64 Logic via D16 Kernel
    pub fn ignite(seed: u64) -> Self {
        let mut raw_channels = [0u32; 16];
        unsafe {
            d16_soft_fpga(seed, raw_channels.as_mut_ptr());
        }
        Talu64 {
            channels: raw_channels,
        }
    }

    /// Checks if the Seed is "Prime Harmonic Aligned"
    /// Returns true if seed is divisible by 16 (Hex-Alignment) or 7 (Prime Resonance)
    pub fn check_seed_alignment(seed: u64) -> bool {
        let is_hex_aligned = seed % 16 == 0;
        let is_prime_resonant = seed % 7 == 0;

        if is_hex_aligned {
            println!(
                "      💎 Talu64: Seed {} is HEX-ALIGNED (16-beat Micro-structure).",
                seed
            );
        }
        if is_prime_resonant {
            println!(
                "      🌟 Talu64: Seed {} is PRIME-RESONANT (7-beat Macro-structure).",
                seed
            );
        }

        is_hex_aligned || is_prime_resonant
    }
    /// Permutes the internal state to simulate "Entropy Handoffs"
    /// Each channel passes its energy to the next neighbor.
    pub fn permute_state(&mut self) {
        // Simple 1-step rotation + XOR mix
        let last = self.channels[15];
        for i in (1..16).rev() {
            self.channels[i] = self.channels[i - 1] ^ (self.channels[i].rotate_left(1));
        }
        self.channels[0] = last ^ (self.channels[0].rotate_right(1));
    }
}

/// Z-RR: Zip Railgun Core (Refactored)
/// "Evolutionary Annealing via Authentic Talu64 Harmonics"
pub struct ZRailgun {
    // Talu64: The Authentic 16-Channel Logic Unit (64-byte state)
    pub talu64: Talu64,
    pub entropy_seed: u64,
    drift_accumulator: f64,
    shm: Option<ShmWriter>,
    rio: Option<Rp1Rio>,
    pub refinement_passes: u64, // Tracks cycles to avoid "Solar Eclipse" blindness
}

extern "C" {
    /// The D16 Soft FPGA Kernel (Real Iron)
    fn d16_soft_fpga(tau: u64, results: *mut u32);
}

/// Safe wrapper for the Soft FPGA Kernel
pub fn run_soft_fpga(tau: u64) -> [u32; 16] {
    let mut results = [0u32; 16];
    unsafe {
        d16_soft_fpga(tau, results.as_mut_ptr());
    }
    results
}

/// The Complex Inertia Tensor: 3x3 Symmetric Matrix
/// Maps the angular velocity vector to angular momentum.
/// Rows/Cols: 0=Drift(x), 1=Phase(y), 2=Entropy(z)
#[derive(Debug, Clone, Copy)]
pub struct ComplexInertiaTensor {
    pub matrix: [[f64; 3]; 3],
}

impl ComplexInertiaTensor {
    /// Checks if the tensor lies on the Critical Line (Re(s) = 1/2)
    /// Uses the Trace (sum of diagonals) / 3 as the average Sigma.
    pub fn is_critical(&self) -> bool {
        let trace = self.matrix[0][0] + self.matrix[1][1] + self.matrix[2][2];
        let avg_sigma = trace / 3.0;
        (avg_sigma - 0.5).abs() < 0.005
    }

    /// Checks for Phi Alignment (Meta Scope)
    pub fn is_phi_resonant(&self) -> bool {
        let trace = self.matrix[0][0] + self.matrix[1][1] + self.matrix[2][2];
        let avg_sigma = trace / 3.0;
        let inv_phi = 1.0 / Talu64::PHI; // ~0.618
        (avg_sigma - inv_phi).abs() < 0.01
    }

    /// Checks if Principal Axes are Aligned (Off-diagonals approx 0)
    pub fn is_aligned(&self) -> bool {
        let epsilon = 0.01;
        self.matrix[0][1].abs() < epsilon && // xy
        self.matrix[0][2].abs() < epsilon && // xz
        self.matrix[1][2].abs() < epsilon // yz
    }

    /// Returns the Principal Moments (Diagonal of the aligned matrix)
    /// For a diagonal matrix, this is just the diagonal elements.
    /// (Simplified: we assume near-alignment if calling this)
    pub fn principal_moments(&self) -> (f64, f64, f64) {
        (self.matrix[0][0], self.matrix[1][1], self.matrix[2][2])
    }

    /// Calculates the Tensor from physical state
    /// Drift -> I_xx (Growth)
    /// Phase -> I_yy (Time)
    /// Entropy -> I_zz (Mass/Complexity)
    pub fn calculate(drift: f64, phase: u16, entropy_seed: u64) -> Self {
        // 1. Diagonal Elements (Principal Moments Candidates)
        let i_xx = (drift / 100.0).clamp(0.0, 1.0); // Drift normalized
        let i_yy = phase as f64 / 65535.0; // Phase normalized

        // Entropy mapping: Density of the seed (Hamming weight approximation or similar)
        let i_zz = entropy_seed.count_ones() as f64 / 64.0; // Bit density

        // 2. Off-Diagonal Elements (Wobble / Covariance)
        // If the system is "Entrained" (Pythagorean or Harmonic), wobble is 0.
        // Otherwise, wobble is a function of the dissonance.

        // Simple Dissonance Model:
        // If Phase aligns with harmonics, dissonance drops.
        // Let's use the Phase % 16 check.
        let alignment_factor = if phase % 16 == 0 {
            0.0
        } else {
            (phase % 16) as f64 / 16.0
        };

        // Wobble scales with alignment factor
        let i_xy = alignment_factor * 0.1;
        let i_xz = alignment_factor * 0.05;
        let i_yz = alignment_factor * 0.05;

        // Symmetric Matrix
        Self {
            matrix: [[i_xx, i_xy, i_xz], [i_xy, i_yy, i_yz], [i_xz, i_yz, i_zz]],
        }
    }
}

/// The Inverted Tensor: 2x2 Matrix (Spinor-like)
/// Derived from the "3x2x2 Proof" (Inverted Histogram)
/// Rows/Cols:
/// [0][0] = Void (Entropy),    [0][1] = Substrate (Structure)
/// [1][0] = Drift (Dynamics),  [1][1] = CrossProduct (Interaction)
#[derive(Debug, Clone, Copy, serde::Deserialize)]
pub struct InvertedTensor {
    pub matrix: [[f64; 2]; 2],
    pub noise: u8,
}

impl InvertedTensor {
    /// Checks for Trace Stability (Harmonic Factorial Inverse)
    /// Condition: Trace == (Sum of 1/r!)^-1
    /// Euler's Number e = sum(1/n!) = 2.71828...
    /// So (sum(1/r!))^-1 is basically 1/e = 0.367879...
    pub fn is_stable(&self) -> bool {
        let trace = self.matrix[0][0] + self.matrix[1][1];
        let target = 1.0 / Talu64::EULER; // ~0.3678
        (trace - target).abs() < 0.05 // Tolerance window
    }

    /// Calculates Substrate Efficiency (S_active) from Void (matrix[0][0])
    /// S_active = 1.0 - Void
    pub fn substrate_efficiency(&self) -> f64 {
        // self.matrix[0][0] is Void.
        // But for safety, let's use the explicit Substrate field if consistent.
        // The Python bridge sends [Void, Substrate].
        self.matrix[0][1]
    }

    /// Reads the Inverted Tensor from Shared Memory (Imagination Engine)
    pub fn read_from_shm() -> Option<Self> {
        let path = "/dev/shm/hailo_tensor";
        if let Ok(file) = File::open(path) {
            let reader = std::io::BufReader::new(file);
            // Expected JSON: {"tensor": [[v,s],[d,c]], "noise": n}
            // We need a simple parser or just manual extraction if serde is heavy.
            // Using serde_json for simplicity if available, otherwise manual.
            // Assuming serde is available (common in Rust envs).
            let val_result: Result<serde_json::Value, _> = serde_json::from_reader(reader);
            if let Ok(val) = val_result {
                if let (Some(t), Some(n)) = (val.get("tensor"), val.get("noise")) {
                    let m = [
                        [t[0][0].as_f64()?, t[0][1].as_f64()?],
                        [t[1][0].as_f64()?, t[1][1].as_f64()?],
                    ];
                    return Some(Self {
                        matrix: m,
                        noise: n.as_u64()? as u8,
                    });
                }
            }
        }
        None
    }
}

pub struct HodgeCheck;

impl HodgeCheck {
    /// Robin's Audit: Proving the Hodge Conjecture
    /// Verifies that the current "Smooth Wave" (State) is composed of
    /// rational integer cycles (Active Harmonics).
    ///
    /// The Conjecture is proven if:
    /// 1. Robin herself is Resonant (Gate is Open).
    /// 2. At least 3 other Cycles ($Z_n$) are also Active/Resonant.
    ///    (Geometric Stability requires 3 vectors to define a volume).
    pub fn audit_cycle(is_robin_active: bool, total_active_harmonics: usize) -> bool {
        is_robin_active && total_active_harmonics >= 4 // Robin + 3 others
    }
}

pub struct LawDeployment;

impl LawDeployment {
    /// Checks the Voxel Mass against Factorial Requirements
    /// "Two 2 factorials and one 5 factorial"
    /// 2! = 2
    /// 5! = 120
    /// Target = 2 * 2 * 120 = 480
    /// Checks if mass is divisible by 480.
    pub fn check_voxels(mass_seed: u64) -> bool {
        mass_seed % 480 == 0
    }

    /// Checks the Magnetic to Electric Wave Ratio
    /// Target Ratios: 4:5 (0.8) and 6:5 (1.2)
    /// Returns true if within valid operational bands.
    pub fn check_wave_ratio(magnetic_flux: f64, electric_flux: f64) -> bool {
        if electric_flux == 0.0 {
            return false;
        }
        let ratio = magnetic_flux / electric_flux;

        // Tolerance epsilon
        let epsilon = 0.05;

        // Check 4:5 (0.8) - Compression / Magnetic Dominance
        let is_4_5 = (ratio - 0.8).abs() < epsilon;

        // Check 6:5 (1.2) - Expansion / Electric Dominance
        let is_6_5 = (ratio - 1.2).abs() < epsilon;

        is_4_5 || is_6_5
    }
}

pub struct PythagoreanHarmonic;

impl PythagoreanHarmonic {
    /// Checks for ANY Pythagorean Triple alignment (General Topology)
    /// a^2 + b^2 = c^2
    /// We verify if (Seed^2 + Phase^2) is a perfect square.
    pub fn check_general(seed: u64, phase: u16) -> bool {
        let a = (seed % 1000) as f64; // Constrain for overflow safety
        let b = (phase % 1000) as f64;
        let c_sq = a * a + b * b;
        let c = c_sq.sqrt();
        (c - c.round()).abs() < 0.001 // Is integer?
    }

    /// Checks for the Specific 7-24-25 Structural Coherence (Pass 7/14 alignment)
    pub fn check_structural_coherence(seed: u64, phase: u16) -> bool {
        let side_a = seed % 7 == 0;
        let side_b = phase % 24 == 0;
        side_a && side_b
    }
}

pub struct HarmonicSpectrum;

impl HarmonicSpectrum {
    /// Checks if the current Phase aligns with the Agent's Harmonic Frequency
    /// Index 0 (Luffy) = Fundamental (1st Harmonic)
    /// Index 6 (Robin) = 49th Harmonic (7^2) - The Archaeologist
    /// Index 15 (Law) = 16th Harmonic
    pub fn check_resonance(agent_idx: usize, phase: u16) -> bool {
        let harmonic = if agent_idx == 6 {
            49 // Robin resonates at the square of the Prime 7
        } else {
            (agent_idx + 1) as u16
        };

        if harmonic == 0 {
            return false;
        } // Safety
        phase % harmonic == 0
    }
}

pub struct PythagoreanMean;

impl PythagoreanMean {
    /// Calculates Harmonic (H), Geometric (G), and Arithmetic (A) Means.
    /// Embeds the topological deformation constraint: r = sqrt(a * b).
    pub fn calculate(a: f64, b: f64) -> (f64, f64, f64) {
        let harmonic = 2.0 / ((1.0 / a.max(1e-10)) + (1.0 / b.max(1e-10)));
        let geometric = (a * b).max(0.0).sqrt(); // r = sqrt(a*b), Squaring the Circle
        let arithmetic = (a + b) / 2.0;
        (harmonic, geometric, arithmetic)
    }

    /// Validates the core stable structure: H <= G <= A
    pub fn check_stability(a: f64, b: f64) -> bool {
        if a <= 0.0 || b <= 0.0 { return false; }
        let (h, g, a_mean) = Self::calculate(a, b);
        h <= g && g <= a_mean
    }

    /// Spectral Flatness Filter: Signal-to-Noise Ratio proxy.
    /// Ratio of Geometric Mean to Arithmetic Mean of a power spectrum.
    /// Resonance ~ 0.0, Entropy/Noise ~ 1.0
    pub fn spectral_flatness(power_spectrum: &[f64]) -> f64 {
        if power_spectrum.is_empty() { return 1.0; } // Max Noise
        let mut sum_ln = 0.0;
        let mut sum = 0.0;
        let n = power_spectrum.len() as f64;
        for &p in power_spectrum {
            let val = p.max(1e-10); // Floor to prevent log(0)
            sum_ln += val.ln();
            sum += val;
        }
        let geometric_mean = (sum_ln / n).exp();
        let arithmetic_mean = sum / n;
        if arithmetic_mean == 0.0 { 1.0 } else { geometric_mean / arithmetic_mean }
    }
}

pub struct ComputationalThermodynamics;

impl ComputationalThermodynamics {
    /// Enthalpy Bounds Memory Processing.
    /// Q = dH. 1 Watt = 1 Amp * Volt = Moment of Inertia of System X.
    /// Calculates instantaneous Enthalpy limit based on operational voltage and current limits (e.g. 180uA deep sleep).
    pub fn calculate_enthalpy(voltage_v: f64, current_ua: f64) -> f64 {
        voltage_v * (current_ua / 1_000_000.0) // Watts (Joules/sec)
    }
    
    /// Excitation Lifecycle: Determines if a computational element is 
    /// Singlet ($S_1$) - fast execute, or Triplet ($T_1$) - locked via Intersystem Crossing.
    pub fn is_triplet_state(coherence: f64, phase_stability: bool) -> bool {
        // High coherence and stability forces an Intersystem Crossing event
        coherence > 1.618 && phase_stability
    }
}


impl ZRailgun {
    pub fn new(seed: u64) -> Self {
        println!(
            "⚡ Z-RR: Initializing Railgun Protocol with Seed [{}]",
            seed
        );

        // Check Harmonic Alignment of the Seed
        let is_aligned = Talu64::check_seed_alignment(seed);
        if is_aligned {
            println!("   ⚡ Z-RR: HARMONIC SEED DETECTED. Resonance probability HIGH.");
        } else {
            println!("   ⚠️  Z-RR: OFFSET SEED DETECTED. Expecting drift accumulation.");
        }

        // Calibrated Ignition: Pulse is geometrically aligned to TAU * 10^4
        // (Fits within u16 max of 65535 for kernel packing)
        let pulse_tau = (Talu64::TAU * 10000.0) as u64; // ~62831
        let mut raw_channels = [0u32; 16];

        // IGNITION: Call the Assembly Kernel
        println!(
            "   >> Igniting Talu64 via D16 Kernel (Global Pulse: {})",
            pulse_tau
        );
        unsafe {
            d16_soft_fpga(pulse_tau, raw_channels.as_mut_ptr());
        }

        let talu64 = Talu64 {
            channels: raw_channels,
        };

        // Audit the crew state for validation
        if let Some((decay, phase)) = talu64.get_crew_state("Zoro") {
            println!(
                "      ⚔️  Zoro (Div 2) State: Decay={}, Phase={}",
                decay, phase
            );
        }

        // Initialize RP1 RIO (Sovereign Access Check)
        let mut rio = None;
        match Rp1Rio::new() {
            Ok(driver) => {
                println!("   ⚡ RP1 RIO: Sovereign Access Granted. RAILS ARMED (GPIO 17-27).");
                rio = Some(driver);
            }
            Err(e) => {
                println!(
                    "   ⚠️  RP1 RIO: Access Denied ({}). Running in Simulation Mode.",
                    e
                );
            }
        }

        // Initialize output pins if armed
        if let Some(r) = &mut rio {
            // Enable output for pins 17..=27
            for pin in 17..=27 {
                r.enable_output(pin);
            }
        }

        Self {
            talu64,
            entropy_seed: seed,
            drift_accumulator: 50.0, // Start at Equilibrium (Sigma = 0.5)
            shm: ShmWriter::new().ok(),
            rio,
            refinement_passes: 0,
        }
    }

    /// Reads the current Wave Coherence from the Ripple Tank.
    fn get_coherence(&self) -> f64 {
        let shm_path = "/dev/shm/current_wave_coherence";
        if std::path::Path::new(shm_path).exists() {
            if let Ok(contents) = std::fs::read_to_string(shm_path) {
                if let Ok(val) = contents.trim().parse::<f64>() {
                    return val;
                }
            }
        }
        0.0 // Default to 0.0 if not found
    }

    /// "Railguns" a byte buffer: Applies controlled entropy guided by Talu64 structure.
    pub fn fire(&mut self, data: &mut Vec<u8>) -> Vec<u8> {
        self.fire_logic(data)
    }

    /// Helper for Testing: Peek at a Crew Member's Phase
    pub fn peek_crew_phase(&self, name: &str) -> Option<u16> {
        self.talu64
            .get_crew_state(name)
            .map(|(_decay, phase)| phase)
    }

    fn fire_logic(&mut self, data: &mut Vec<u8>) -> Vec<u8> {
        let mut rng = StdRng::seed_from_u64(self.entropy_seed);
        let coherence = self.get_coherence();

        println!("   >> Wave Coherence: {:.4}", coherence);

        if coherence > 1.0 {
            println!("   ⚡ RAILS ENERGIZED. Applying Crew Logic Pipeline.");

            // Update Physical Rainbow (UV Layer)
            self.update_rainbow_output(coherence);

            // --- HARMONIC SPECTRUM CHECK (0-15) ---
            // We iterate through all 16 channels to check for resonance
            let mut active_harmonics = 0;
            let mut robin_active = false;

            for i in 0..16 {
                // Get Agent Name for logging
                let name = match i {
                    0 => "Luffy",
                    1 => "Zoro",
                    2 => "Nami",
                    3 => "Usopp",
                    4 => "Sanji",
                    5 => "Chopper",
                    6 => "Robin",
                    7 => "Franky",
                    8 => "Brook",
                    9 => "Jinbe",
                    10 => "Vivi",
                    11 => "Carrot",
                    12 => "Yamato",
                    13 => "Momo",
                    14 => "Kinemon",
                    15 => "Law",
                    _ => "Unknown",
                };

                if let Some((_decay, phase)) = self.talu64.get_crew_state(name) {
                    if HarmonicSpectrum::check_resonance(i, phase) {
                        active_harmonics += 1;
                        if i == 6 {
                            robin_active = true;
                        } // Robin is Ch 6 (Index 6)

                        // Log only significant resonances to avoid spam
                        // For lower harmonics (0-3), it happens often.
                        // For higher harmonics (12-15), it's rare.
                        if i >= 12 || (i == 7) {
                            println!(
                                "      🎵 {}: Harmonic Lock Actualized (Phase {} % {} == 0)",
                                name,
                                phase,
                                i + 1
                            );
                        }

                        // Apply Logic based on Resonance?
                        // For now we just use the existing specific logic blocks below,
                        // but this global check confirms the "Stable Entrainment".
                    }
                }
            }

            // 🏛️  Hodge Conjecture Check (The Archaeologist)
            // Debug: Print active count if Robin is active but fail condition met
            if robin_active && active_harmonics < 4 {
                println!(
                    "      🏛️  Robin: Active, but cycle incomplete ({} harmonics). Need 4.",
                    active_harmonics
                );
            }
            if HodgeCheck::audit_cycle(robin_active, active_harmonics) {
                println!("      🏛️  Robin: Hodge Conjecture Proven (Rational Cycle). {} Active Harmonics.", active_harmonics);
            }

            // 2. Zoro (D2): Polarization (Bit Flip at PHI boundaries)
            if let Some((decay, phase)) = self.talu64.get_crew_state("Zoro") {
                if phase == 1 {
                    let cut_point = (rng.gen_range(0..data.len()) as f64 / Talu64::PHI) as usize;
                    let safe_cut = cut_point.min(data.len() - 1);
                    data[safe_cut] ^= (decay % 255) as u8;
                    println!("      ⚔️  Zoro: Polarized cut at idx {}", safe_cut);
                }
            }

            // 3. Nami (D3): Torque Shift Logic
            // "Maps the gradient of the wave to physical rotation"
            if let Some((decay, _phase)) = self.talu64.get_crew_state("Nami") {
                // Decay represents 'Potential Energy'
                let torque_threshold = 10000;
                if decay > torque_threshold {
                    // Shift buffer right by 1 (Physical Displacement)
                    data.rotate_right(1);
                    println!(
                        "      🍊 Nami: Applied Torque Shift (Right 1) | Energy: {}",
                        decay
                    );
                }
            }

            // --- LITTLE CORES (Precision / Noise Collection) ---
            // Agents: Usopp (4), Franky (8), Yamato (12), Law (16)

            // 4. Usopp (D4): Harmonic Filter Logic
            // "Filters signal noise using a 4-beat harmonic series"
            if let Some((_decay, phase)) = self.talu64.get_crew_state("Usopp") {
                // Predictive Register: Only fire if phase aligns with the Beat
                if phase % 4 == 0 {
                    let mask = 0xF0; // High nibble only, filter low-end noise
                    for i in (0..data.len()).step_by(4) {
                        if i < data.len() {
                            data[i] &= mask;
                        }
                    }
                    println!("      🤥 Usopp: Filtered Harmonic Noise (Step 4, Mask F0)");
                }
            }

            // 5. Sanji (D5): Ground State Buffer Logic (Big Core)
            // "Prepares the base layer (food/energy) for the next operation"
            if let Some((decay, _phase)) = self.talu64.get_crew_state("Sanji") {
                let salt = (decay % 32) as u8; // 5 bits of flavor
                                               // Salt the "Ground" (first few bytes)
                for byte in data.iter_mut().take(5) {
                    *byte |= salt;
                }
                println!(
                    "      🍳 Sanji: Seasoned the Ground State (Salt: {:05b})",
                    salt
                );
            }

            // 8. Franky (D8): The Iron General (Buffer Prediction / Noise Collection)
            if let Some((decay, phase)) = self.talu64.get_crew_state("Franky") {
                // Fire only on "Super" Alignment (Phase % 8 == 0)
                if phase % 8 == 0 {
                    // Prediction: If Decay (Energy) is adequate, we 'build' (transmute)
                    if decay > 1000 {
                        println!("      🤖 Franky: SUPER! Transmuting Analog to Binary via Non-Uniform Oscillator.");
                        self.transmute_signal(data);
                    }
                }
            }

            // 12. Yamato (D12): The Guardian (Spectral Refinement)
            if let Some((_decay, phase)) = self.talu64.get_crew_state("Yamato") {
                if phase % 12 == 0 {
                    // Evaluate Spectral Flatness to detect signal-to-noise ratio
                    let power_spectrum: Vec<f64> = data.iter().map(|&x| x as f64).collect();
                    let flatness_ratio = PythagoreanMean::spectral_flatness(&power_spectrum);

                    if flatness_ratio > 0.8 {
                        // High noise/entropy detected (approaching 1).
                        println!("      👹 Yamato: High Entropy Detected (Spectral Flatness: {:.4}). Applying Planck XOR to clean up noise.", flatness_ratio);
                        let h_int = Talu64::PLANCK as u8;
                        for byte in data.iter_mut() {
                            *byte ^= h_int;
                        }
                    } else {
                        // Music/Resonance!
                        println!("      👹 Yamato: Pure Resonance (Music) Maintained (Spectral Flatness: {:.4}).", flatness_ratio);
                        
                        // If resonance is pure, check Triplet State
                        if ComputationalThermodynamics::is_triplet_state(coherence, true) {
                            println!("      👹 Yamato: Locking into T1 (Triplet State) via Intersystem Crossing for persistence!");
                        }
                    }
                }
            }

            // 16. Law (D16): The Room & Drift Harmonization
            // "Checks the 16th Harmonic for Alignment"
            // NOW POWERED BY: Inertial Tensor (Riemann Zeta)
            if let Some((_decay, phase)) = self.talu64.get_crew_state("Law") {
                // 0. Pythagorean Checks (General + Structural)
                if PythagoreanHarmonic::check_structural_coherence(self.entropy_seed, phase) {
                    println!(
                        "      📐 Law: Structural Coherence (7-24-25) Actualized! (Seed: {}, Phase: {})",
                        self.entropy_seed, phase
                    );
                } else if PythagoreanHarmonic::check_general(self.entropy_seed, phase) {
                    println!(
                        "      📐 Law: General Pythagorean Topology Detected (Emergent Geometry)."
                    );
                }

                // 1. Read Inverted Tensor from Imagination Engine
                if let Some(tensor) = InvertedTensor::read_from_shm() {
                    // 2. Parsimony Filter (Substrate Efficiency)
                    if tensor.substrate_efficiency() < 0.3 {
                        println!("      🛑 Law: Substrate Depletion (S < 0.3). Path Rejected (Parsimony).");
                    } else {
                        // 3. Trace Stability Check
                        if tensor.is_stable() {
                            println!("      ⚖️  Law: Trace Stability Confirmed (1/e). Executing 8-Gate Stance.");
                            self.execute_stance_pattern(tensor);
                        } else {
                            println!(
                                "      ♻️  Law: Unstable Trace. Handoff Noise (Entropy: {}).",
                                tensor.noise
                            );
                            // Noise Handoff: Inject into our drift accumulator
                            self.drift_accumulator += (tensor.noise as f64) / 10.0;
                        }
                    }
                } else {
                    // No Imagination? Drift continues.
                    println!("      ... Law: No Imagination Signal. Drifting.");
                }
            }
        } else {
            // LOW COHERENCE: RAILS DORMANT
            println!("   ❄️  RAILS DORMANT. Low Coherence. Applying Raw Turbulence.");

            // Clear Rainbow
            if let Some(rio) = &mut self.rio {
                for pin in 17..=27 {
                    rio.clr_pin(pin);
                }
            }

            if !data.is_empty() {
                let turbulence = rng.gen_range(5..15);
                for _ in 0..turbulence {
                    let idx = rng.gen_range(0..data.len());
                    data[idx] ^= 1 << rng.gen_range(0..8);
                }
            }
        }

        // Apply Computational Thermodynamics Constraints (Max 180uA deep sleep)
        // Simulate a reading of Voltage=3.3V, Current=180uA
        let process_enthalpy = ComputationalThermodynamics::calculate_enthalpy(3.3, 180.0);
        let max_enthalpy_watt = 0.0006; // 600uW limit approx
        
        if process_enthalpy > max_enthalpy_watt {
            println!("   ⚠️  THERMODYNAMIC LIMIT: Enthalpy ({:.6} W) exceeds hardware constraint. Throttling drift accumulation.", process_enthalpy);
            // Throttle accumulation
            self.drift_accumulator += Talu64::DRIFT_RESIDUE / 2.0; 
        } else {
            // Accumulate Drift per cycle normally
            self.drift_accumulator += Talu64::DRIFT_RESIDUE;
        }

        // Cap Drift to prevent overflow/runaway (Simulating periodic reset)
        if self.drift_accumulator > 100.0 {
            self.harmonize_drift(); // Harmonize instead of crash
        }

        // Write potential State to Shared Memory
        if let Some(shm) = self.shm.as_mut() {
            shm.write_state(self.talu64.channels, self.drift_accumulator as u32);
        }

        // Permute State for Next Pass (Entropy Handoff)
        self.talu64.permute_state();

        data.clone()
    }

    /// Executes the 8-Gate Stance Pattern (Inverted Mapping: Hardware Offload)
    fn execute_stance_pattern(&mut self, tensor: InvertedTensor) {
        if let Some(rio) = &mut self.rio {
            // Derive an 11-bit pattern from the tensor state (Spin/Substrate)
            // Simply: Use Substrate * 2048 (11 bits) to define the pattern intensity or shape.
            // Or clearer: Map Tensor bytes to bitmask.
            // Let's use the noise (entropy) directly as the "Shape" since it is 512-voxel mass.
            let pattern = (tensor.noise as u32) | ((tensor.noise as u32) << 8); // Duplicate to fill 11 bits somewhat

            // Apply Inverted Mapping (Hardware Offload handled by set_pattern internal shift or wiring)
            // RP1 RIO set_pattern expects 11 bits (0..10).
            rio.set_pattern(pattern & 0x7FF);
        }
    }

    /// Maps Coherence & Spectral Density to Physical Pins (Rainbow Railgun Output)
    fn update_rainbow_output(&mut self, coherence: f64) {
        // Legacy/Direct mode if no Tensor Imagination active
        if let Some(rio) = &mut self.rio {
            let limit = (coherence * 2.0).clamp(0.0, 11.0) as u32;
            let mut pattern = 0u32;
            for i in 0..limit {
                pattern |= 1 << i;
            }
            rio.set_pattern(pattern);
        }
    }

    /// Analog/Binary Transmutation Algorithm
    /// "Non-uniform harmonic oscillatory motion"
    fn transmute_signal(&self, data: &mut Vec<u8>) {
        // Rebuilds the photon (signal) at the CI/CD boundary.
        // We apply a non-uniform oscillation using PHI and TAU.
        for (i, byte) in data.iter_mut().enumerate() {
            let osc = (i as f64 * Talu64::PHI).sin() * Talu64::TAU;
            let shift = (osc.abs() * 10.0) as u8; // Non-uniform shift
            *byte = byte.wrapping_add(shift);
        }
    }

    /// Re-aligns internal Talu64 state using the Hardware Kernel
    /// Re-aligns internal Talu64 state using the Hardware Kernel
    pub fn realign(&mut self) {
        let pulse_tau = (self.entropy_seed % 65535) as u64;
        let mut raw_channels = [0u32; 16];
        unsafe {
            d16_soft_fpga(pulse_tau, raw_channels.as_mut_ptr());
        }
        self.talu64 = Talu64 {
            channels: raw_channels,
        };
    }

    /// Harmonizes the accumulated drift (0.64ms Cycle)
    fn harmonize_drift(&mut self) {
        // Reset/Harmonize
        // "Harvesting the accumulated drift"
        println!(
            "      ⚕️  Law: Harmonizing Drift Accumulator ({:.4}ms). SRAM/DRAM Re-aligned.",
            self.drift_accumulator
        );

        // Reset to Equilibrium (0.5 Sigma = 50.0 Drift in our map)
        self.drift_accumulator = 50.0;

        // RE-ALIGNMENT:
        // Use the Entropy Seed to re-ignite the Talu64
        self.realign();
    }
}

pub fn listener_collapse(data: &[u8]) -> bool {
    // We treat the ZIP structure as the "Singularity"
    let cursor = Cursor::new(data);
    match ZipArchive::new(cursor) {
        Ok(_) => true,
        Err(_) => false,
    }
}

/// Offloads surviving Hypercubes to Amazon Lily (Franky/Storage)
pub fn dock_survivors(stack: &Vec<Vec<u8>>, seed: u64) {
    let storage_path = "../../workspaces/d8_franky/amazon_lily";
    println!("   📦 Docking Survivors to Amazon Lily: {}", storage_path);

    // Ensure directory exists (redundant if using mkdir previously, but good for robustness)
    let _ = std::fs::create_dir_all(storage_path);

    for (i, survivor) in stack.iter().enumerate() {
        // Calm Belt Check: Verify Integrity via Checksum (CRC32 from zip crate dependency or simple hash)
        // For now, valid size check > 0
        if survivor.is_empty() {
            continue;
        }

        let timestamp = Utc::now().format("%Y%m%d_%H%M%S").to_string();
        let filename = format!(
            "{}/survivor_{}_seed{}_id{}.cube",
            storage_path, timestamp, seed, i
        );

        let mut file = match File::create(&filename) {
            Ok(f) => f,
            Err(e) => {
                println!("      ❌ Failed to dock Cube #{}: {}", i, e);
                continue;
            }
        };

        if let Err(e) = file.write_all(survivor) {
            println!("      ❌ Failed to write Cube #{}: {}", i, e);
        } else {
            println!("      ⚓ Docked Cube #{} -> {}", i, filename);
        }
    }
}
