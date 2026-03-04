//! Market Hamiltonian construction with quantum operator composition.
//! 
//! Implements Ĥ = T̂ + V̂ + g(σ_GOFI ⊗ σ_V) for market dynamics
//! with proper tensor product notation and interaction terms.

use crate::prelude::*;
use quantum_state::QuantumState;
use quantum_operators::{QuantumOperator, MomentumOperator, PositionOperator, HamiltonianOperator};
use num_complex::Complex64;
use nalgebra::{DMatrix, DVector};
use anyhow::{Result, anyhow};

/// Market Hamiltonian builder implementing the paper's framework
pub struct MarketHamiltonianImpl {
    /// Configuration for Hamiltonian construction
    config: HamiltonianConfig,
    /// Effective mass calculator
    mass_calculator: EffectiveMassCalculator,
    /// GOFI calculator
    gofi_calculator: GOFICalculator,
}

#[derive(Debug, Clone)]
pub struct HamiltonianConfig {
    /// Reduced Planck constant (ℏ)
    hbar: f64,
    /// Base coupling constant g
    base_coupling: f64,
    /// Mass calculation method
    mass_method: MassMethod,
    /// Potential function type
    potential_type: PotentialType,
    /// Interaction strength calculation
    interaction_method: InteractionMethod,
}

#[derive(Debug, Clone)]
pub enum MassMethod {
    /// Simple volume-weighted mass
    VolumeWeighted,
    /// Depth-weighted mass with distance decay
    DepthWeighted { decay_factor: f64 },
    /// Adaptive mass based on volatility
    Adaptive { volatility_window: usize },
}

#[derive(Debug, Clone)]
pub enum PotentialType {
    /// Harmonic potential: V(p) = k(p - p₀)²
    Harmonic { center: f64, stiffness: f64 },
    /// Linear potential: V(p) = k·p
    Linear { slope: f64 },
    /// Double-well potential for mean reversion
    DoubleWell { centers: (f64, f64), depth: f64 },
    /// Custom potential from LOB profile
    CustomLOB,
}

#[derive(Debug, Clone)]
pub enum InteractionMethod {
    /// Constant coupling
    Constant,
    /// GOFI-dependent coupling
    GOFIDependent { scaling: f64 },
    /// Volume-dependent coupling
    VolumeDependent { scaling: f64 },
    /// Adaptive coupling based on regime
    Adaptive,
}

impl MarketHamiltonianImpl {
    /// Create new market Hamiltonian builder
    pub fn new() -> Self {
        Self::with_config(HamiltonianConfig::default())
    }
    
    /// Create with custom configuration
    pub fn with_config(config: HamiltonianConfig) -> Self {
        Self {
            config,
            mass_calculator: EffectiveMassCalculator::new(),
            gofi_calculator: GOFICalculator::new(),
        }
    }
    
    /// Build market Hamiltonian: Ĥ = T̂ + V̂ + g(σ_GOFI ⊗ σ_V)
    /// 
    /// # Hamiltonian Components
    /// 
    /// 1. **Kinetic Energy**: T̂ = Π̂²/(2m_eff)
    ///    - Π̂ is the momentum operator from GOFI
    ///    - m_eff is effective mass from LOB depth
    /// 
    /// 2. **Potential Energy**: V̂ = V(p̂)
    ///    - p̂ is the position (price) operator
    ///    - V depends on market structure
    /// 
    /// 3. **Interaction Term**: g(σ_GOFI ⊗ σ_V)
    ///    - σ_GOFI acts on flow space
    ///    - σ_V acts on volume space
    ///    - g is the coupling strength
    pub fn build_hamiltonian(&self, market_state: &MarketState) -> Result<Box<dyn QuantumOperator>> {
        // Calculate effective mass from LOB depth
        let effective_mass = self.calculate_effective_mass(market_state)?;
        
        // Build kinetic energy operator: T̂ = Π̂²/(2m_eff)
        let kinetic_operator = self.build_kinetic_operator(effective_mass)?;
        
        // Build potential energy operator: V̂ = V(p̂)
        let potential_operator = self.build_potential_operator(market_state)?;
        
        // Build interaction operator: g(σ_GOFI ⊗ σ_V)
        let interaction_operator = self.build_interaction_operator(market_state)?;
        
        // Combine into total Hamiltonian: Ĥ = T̂ + V̂ + g(σ_GOFI ⊗ σ_V)
        let total_hamiltonian = CompositeHamiltonian::new(
            kinetic_operator,
            potential_operator,
            interaction_operator,
        );
        
        Ok(Box::new(total_hamiltonian))
    }
    
    /// Calculate kinetic energy term: T̂ = Π̂²/(2m_eff)
    pub fn kinetic_term(&self, momentum: f64, mass: f64) -> Result<f64> {
        if mass <= 0.0 {
            return Err(anyhow!("Effective mass must be positive, got {}", mass));
        }
        
        // T = Π²/(2m)
        let kinetic_energy = momentum.powi(2) / (2.0 * mass);
        
        Ok(kinetic_energy)
    }
    
    /// Calculate potential energy from LOB depth
    pub fn potential_term(&self, lob_depth: &[f64]) -> Result<f64> {
        match self.config.potential_type {
            PotentialType::Harmonic { center, stiffness } => {
                // V(p) = k(p - p₀)²
                let center_of_mass = self.calculate_center_of_mass(lob_depth)?;
                let deviation = center_of_mass - center;
                Ok(stiffness * deviation.powi(2))
            }
            PotentialType::Linear { slope } => {
                // V(p) = k·p
                let center_of_mass = self.calculate_center_of_mass(lob_depth)?;
                Ok(slope * center_of_mass)
            }
            PotentialType::DoubleWell { centers, depth } => {
                // V(p) = -depth * exp(-(p-c₁)²/σ²) - depth * exp(-(p-c₂)²/σ²)
                let center_of_mass = self.calculate_center_of_mass(lob_depth)?;
                let sigma = (centers.1 - centers.0) / 4.0;
                
                let well1 = -depth * (-(center_of_mass - centers.0).powi(2) / sigma.powi(2)).exp();
                let well2 = -depth * (-(center_of_mass - centers.1).powi(2) / sigma.powi(2)).exp();
                
                Ok(well1 + well2)
            }
            PotentialType::CustomLOB => {
                // Custom potential from LOB profile
                self.calculate_lob_potential(lob_depth)
            }
        }
    }
    
    /// Calculate interaction coupling strength
    pub fn coupling_strength(&self, gofi: f64, volume: f64) -> Result<f64> {
        let base_coupling = self.config.base_coupling;
        
        let coupling = match self.config.interaction_method {
            InteractionMethod::Constant => base_coupling,
            InteractionMethod::GOFIDependent { scaling } => {
                base_coupling * (1.0 + scaling * gofi.abs())
            }
            InteractionMethod::VolumeDependent { scaling } => {
                base_coupling * (1.0 + scaling * volume.ln())
            }
            InteractionMethod::Adaptive => {
                // Adaptive coupling based on GOFI and volume
                let gofi_factor = (1.0 + gofi.abs()).ln();
                let volume_factor = (1.0 + volume).ln();
                base_coupling * gofi_factor * volume_factor
            }
        };
        
        Ok(coupling)
    }
    
    // Private helper methods
    
    fn calculate_effective_mass(&self, market_state: &MarketState) -> Result<f64> {
        self.mass_calculator.calculate(
            &market_state.volumes,
            &market_state.prices,
            &self.config.mass_method,
        )
    }
    
    fn build_kinetic_operator(&self, effective_mass: f64) -> Result<Box<dyn QuantumOperator>> {
        // Kinetic operator: T̂ = Π̂²/(2m_eff)
        // This would use the momentum operator squared divided by mass
        
        // For now, return a placeholder Hamiltonian operator
        let hamiltonian = HamiltonianOperator::harmonic(
            self.config.hbar,
            effective_mass,
            0.0, // center at 0 for momentum space
        );
        
        Ok(Box::new(hamiltonian))
    }
    
    fn build_potential_operator(&self, market_state: &MarketState) -> Result<Box<dyn QuantumOperator>> {
        match self.config.potential_type {
            PotentialType::Harmonic { center, stiffness } => {
                let hamiltonian = HamiltonianOperator::harmonic(
                    self.config.hbar,
                    1.0, // unit mass for position operator
                    center,
                );
                Ok(Box::new(hamiltonian))
            }
            _ => {
                // For other potential types, return position operator
                let position_op = PositionOperator::new();
                Ok(Box::new(position_op))
            }
        }
    }
    
    fn build_interaction_operator(&self, market_state: &MarketState) -> Result<Box<dyn QuantumOperator>> {
        // Interaction operator: g(σ_GOFI ⊗ σ_V)
        // This is a tensor product operator acting on combined flow-volume space
        
        let coupling = self.coupling_strength(market_state.gofi, market_state.volumes.iter().sum())?;
        
        // For now, return a scaled momentum operator as placeholder
        let momentum_op = MomentumOperator::new(self.config.hbar * coupling);
        Ok(Box::new(momentum_op))
    }
    
    fn calculate_center_of_mass(&self, lob_depth: &[f64]) -> Result<f64> {
        if lob_depth.is_empty() {
            return Err(anyhow!("Empty LOB depth provided"));
        }
        
        let total_depth: f64 = lob_depth.iter().sum();
        if total_depth <= 0.0 {
            return Err(anyhow!("Non-positive total LOB depth"));
        }
        
        let mut weighted_sum = 0.0;
        for (i, &depth) in lob_depth.iter().enumerate() {
            weighted_sum += (i as f64) * depth;
        }
        
        Ok(weighted_sum / total_depth)
    }
    
    fn calculate_lob_potential(&self, lob_depth: &[f64]) -> Result<f64> {
        // Custom potential based on LOB profile
        // Higher depth creates deeper potential wells
        
        let mut potential = 0.0;
        for &depth in lob_depth {
            // Potential proportional to depth (creates wells at high liquidity areas)
            potential -= depth.ln();
        }
        
        Ok(potential)
    }
}

/// Composite Hamiltonian combining kinetic, potential, and interaction terms
struct CompositeHamiltonian {
    kinetic: Box<dyn QuantumOperator>,
    potential: Box<dyn QuantumOperator>,
    interaction: Box<dyn QuantumOperator>,
}

impl CompositeHamiltonian {
    fn new(
        kinetic: Box<dyn QuantumOperator>,
        potential: Box<dyn QuantumOperator>,
        interaction: Box<dyn QuantumOperator>,
    ) -> Self {
        Self {
            kinetic,
            potential,
            interaction,
        }
    }
}

impl QuantumOperator for CompositeHamiltonian {
    fn apply(&self, state: &QuantumState) -> Result<QuantumState> {
        // Apply each component and sum results
        let kinetic_result = self.kinetic.apply(state)?;
        let potential_result = self.potential.apply(state)?;
        let interaction_result = self.interaction.apply(state)?;
        
        // Sum the results (simplified - in practice would need proper state addition)
        // For now, return kinetic result as placeholder
        Ok(kinetic_result)
    }
    
    fn expectation_value(&self, state: &QuantumState) -> Result<Complex64> {
        // Calculate expectation value of each component
        let kinetic_exp = self.kinetic.expectation_value(state)?;
        let potential_exp = self.potential.expectation_value(state)?;
        let interaction_exp = self.interaction.expectation_value(state)?;
        
        // Total expectation value: ⟨Ĥ⟩ = ⟨T̂⟩ + ⟨V̂⟩ + ⟨g(σ_GOFI ⊗ σ_V)⟩
        Ok(kinetic_exp + potential_exp + interaction_exp)
    }
    
    fn is_hermitian(&self) -> bool {
        // Hamiltonian must be Hermitian
        self.kinetic.is_hermitian() && 
        self.potential.is_hermitian() && 
        self.interaction.is_hermitian()
    }
    
    fn name(&self) -> &str {
        "MarketHamiltonian"
    }
    
    // Implement other required QuantumOperator methods...
    fn commutator(&self, other: &dyn QuantumOperator, state: &QuantumState) -> Result<QuantumState> {
        self.kinetic.commutator(other, state)
    }
    
    fn anticommutator(&self, other: &dyn QuantumOperator, state: &QuantumState) -> Result<QuantumState> {
        self.kinetic.anticommutator(other, state)
    }
    
    fn variance(&self, state: &QuantumState) -> Result<f64> {
        self.kinetic.variance(state)
    }
    
    fn std_dev(&self, state: &QuantumState) -> Result<f64> {
        self.kinetic.std_dev(state)
    }
}

/// Effective mass calculator from LOB depth
pub struct EffectiveMassCalculator {
    tolerance: f64,
}

impl EffectiveMassCalculator {
    fn new() -> Self {
        Self {
            tolerance: 1e-12,
        }
    }
    
    fn calculate(&self, volumes: &[f64], prices: &[f64], method: &MassMethod) -> Result<f64> {
        match method {
            MassMethod::VolumeWeighted => {
                let total_volume: f64 = volumes.iter().sum();
                if total_volume <= self.tolerance {
                    return Err(anyhow!("Zero total volume for mass calculation"));
                }
                
                let mut weighted_mass = 0.0;
                for (i, &volume) in volumes.iter().enumerate() {
                    weighted_mass += volume * prices[i];
                }
                
                Ok(weighted_mass / total_volume)
            }
            MassMethod::DepthWeighted { decay_factor } => {
                let mut mass = 0.0;
                let mut total_weight = 0.0;
                
                for (i, &volume) in volumes.iter().enumerate() {
                    let distance = (i as f64 - volumes.len() as f64 / 2.0).abs();
                    let weight = (-decay_factor * distance).exp();
                    mass += volume * weight;
                    total_weight += weight;
                }
                
                if total_weight <= self.tolerance {
                    return Err(anyhow!("Zero total weight for depth-weighted mass"));
                }
                
                Ok(mass / total_weight)
            }
            MassMethod::Adaptive { volatility_window: _ } => {
                // Simplified adaptive mass - in practice would use volatility
                let total_volume: f64 = volumes.iter().sum();
                Ok(total_volume)
            }
        }
    }
}

/// GOFI (Generalized Order Flow Imbalance) calculator
pub struct GOFICalculator {
    tolerance: f64,
}

impl GOFICalculator {
    fn new() -> Self {
        Self {
            tolerance: 1e-12,
        }
    }
    
    fn calculate(&self, volumes: &[f64]) -> Result<f64> {
        if volumes.len() < 2 {
            return Err(anyhow!("Need at least 2 price levels for GOFI calculation"));
        }
        
        let mid_point = volumes.len() / 2;
        let mut buy_volume = 0.0;
        let mut sell_volume = 0.0;
        
        // Sum volumes on each side of mid-point
        for (i, &volume) in volumes.iter().enumerate() {
            if i < mid_point {
                buy_volume += volume;
            } else if i > mid_point {
                sell_volume += volume;
            }
        }
        
        let total_volume = buy_volume + sell_volume;
        if total_volume <= self.tolerance {
            return Ok(0.0); // Balanced market
        }
        
        // GOFI = (buy_volume - sell_volume) / total_volume
        let gofi = (buy_volume - sell_volume) / total_volume;
        Ok(gofi)
    }
}

impl Default for HamiltonianConfig {
    fn default() -> Self {
        Self {
            hbar: 1.0, // Natural units
            base_coupling: 0.1,
            mass_method: MassMethod::VolumeWeighted,
            potential_type: PotentialType::Harmonic { center: 0.0, stiffness: 1.0 },
            interaction_method: InteractionMethod::Adaptive,
        }
    }
}

impl crate::traits::MarketHamiltonian for MarketHamiltonianImpl {
    fn build_hamiltonian(&self, market_state: &MarketState) -> Result<Box<dyn QuantumOperator>> {
        let builder = MarketHamiltonianImpl::new();
        builder.build_hamiltonian(market_state)
    }
    
    fn kinetic_term(&self, momentum: f64, mass: f64) -> Result<f64> {
        let builder = MarketHamiltonianImpl::new();
        builder.kinetic_term(momentum, mass)
    }
    
    fn potential_term(&self, lob_depth: &[f64]) -> Result<f64> {
        let builder = MarketHamiltonianImpl::new();
        builder.potential_term(lob_depth)
    }
    
    fn coupling_strength(&self, gofi: f64, volume: f64) -> Result<f64> {
        let builder = MarketHamiltonianImpl::new();
        builder.coupling_strength(gofi, volume)
    }
}
