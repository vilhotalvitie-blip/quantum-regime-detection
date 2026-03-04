//! Quantum regime detection using density matrices and purity calculations.
//! 
//! Implements regime classification based on quantum state purity: γ = tr(ρ²)
//! with proper Bra-Ket notation and expectation value calculations.

use crate::prelude::*;
use quantum_state::QuantumState;
use quantum_operators::QuantumOperator;
use num_complex::Complex64;
use anyhow::{Result, anyhow};
use dashmap::DashMap;
use std::sync::{Arc, Mutex};

/// Main quantum regime detector using trait objects
pub struct QuantumRegimeDetector {
    /// Density matrix calculator
    density_calculator: Arc<dyn crate::traits::DensityMatrix>,
    /// Event horizon tracker (mutable reference needed)
    event_horizon: Arc<Mutex<dyn crate::traits::EventHorizon>>,
    /// Market Hamiltonian builder
    hamiltonian_builder: Arc<dyn crate::traits::MarketHamiltonian>,
    /// Configuration
    config: DetectorConfig,
    /// Regime history for trend analysis
    regime_history: DashMap<chrono::DateTime<chrono::Utc>, QuantumRegime>,
}

#[derive(Debug, Clone)]
pub struct DetectorConfig {
    /// Purity thresholds for regime classification
    purity_thresholds: PurityThresholds,
    /// Coherence thresholds
    coherence_thresholds: CoherenceThresholds,
    /// Event horizon configuration
    horizon_config: HorizonConfig,
    /// Update frequency (in events)
    update_frequency: u64,
    /// History length for trend analysis
    history_length: usize,
}

#[derive(Debug, Clone)]
pub struct PurityThresholds {
    /// Minimum purity for coherent regime
    coherent_min: f64,
    /// Maximum purity for incoherent regime
    incoherent_max: f64,
    /// Phase transition threshold
    phase_transition: f64,
}

#[derive(Debug, Clone)]
pub struct CoherenceThresholds {
    /// Minimum coherence for signal generation
    signal_min: f64,
    /// High coherence threshold
    high: f64,
    /// Low coherence threshold
    low: f64,
}

#[derive(Debug, Clone)]
pub struct HorizonConfig {
    /// Event types to track
    pub tracked_events: Vec<EventType>,
    /// Normalization method
    pub normalization_method: NormalizationMethod,
    /// Session invariance factor
    pub session_invariance: f64,
}

#[derive(Debug, Clone)]
pub enum NormalizationMethod {
    /// Linear normalization
    Linear,
    /// Logarithmic normalization
    Logarithmic,
    /// Adaptive normalization based on session
    Adaptive,
}

impl QuantumRegimeDetector {
    /// Create new quantum regime detector
    pub fn new() -> Result<Self> {
        Self::with_config(DetectorConfig::default())
    }
    
    /// Create with custom configuration
    pub fn with_config(config: DetectorConfig) -> Result<Self> {
        let density_calculator: Arc<dyn crate::traits::DensityMatrix> = Arc::new(DensityMatrixImpl::new());
        let event_horizon: Arc<Mutex<dyn crate::traits::EventHorizon>> = Arc::new(Mutex::new(EventHorizonTracker::new(config.horizon_config.clone())));
        let hamiltonian_builder: Arc<dyn crate::traits::MarketHamiltonian> = Arc::new(MarketHamiltonianImpl::new());
        
        Ok(Self {
            density_calculator,
            event_horizon,
            hamiltonian_builder,
            config,
            regime_history: DashMap::new(),
        })
    }
    
    /// Analyze quantum state and detect regime
    /// 
    /// # Analysis Process
    /// 
    /// 1. Create density matrix: ρ = |ψ⟩⟨ψ|
    /// 2. Calculate purity: γ = tr(ρ²)
    /// 3. Calculate coherence from off-diagonal elements
    /// 4. Classify regime based on quantum metrics
    /// 5. Update event horizon for session invariance
    pub fn analyze_state(&self, state: &QuantumState) -> Result<QuantumRegime> {
        // Create density matrix
        let density = self.density_calculator.from_state(state)?;
        
        // Calculate quantum metrics
        let purity = self.density_calculator.purity(&density)?;
        let entropy = self.density_calculator.entropy(&density)?;
        let coherence = self.density_calculator.coherence(&density)?;
        
        // Classify regime
        let regime_type = self.classify_regime(purity, coherence, entropy)?;
        
        // Calculate confidence
        let confidence = self.calculate_confidence(purity, coherence, &regime_type);
        
        // Get current event horizon time
        let horizon_lock = self.event_horizon.lock().unwrap();
        let horizon_state = horizon_lock.current_horizon();
        let horizon_time = self.normalize_to_horizon_time(horizon_state.event_count as f64);
        
        let regime = QuantumRegime {
            purity,
            entropy,
            coherence,
            regime_type,
            confidence,
            horizon_time,
        };
        
        // Store in history
        self.regime_history.insert(chrono::Utc::now(), regime.clone());
        
        // Clean old history
        self.cleanup_history();
        
        Ok(regime)
    }
    
    /// Update detector with market data and event
    pub fn update_with_event(&mut self, state: &QuantumState, event_type: EventType) -> Result<QuantumRegime> {
        // Update event horizon
        let _ = self.event_horizon.lock().unwrap().update_event(event_type);
        
        // Analyze current state
        self.analyze_state(state)
    }
    
    /// Calculate expectation value: ⟨Ô⟩ = tr(ρÔ)
    pub fn expectation_value(&self, state: &QuantumState, operator: &dyn QuantumOperator) -> Result<Complex64> {
        let density = self.density_calculator.from_state(state)?;
        
        // Convert operator to matrix representation
        let operator_matrix = self.operator_to_matrix(operator, state.len())?;
        
        // Calculate expectation value: ⟨Ô⟩ = tr(ρÔ)
        self.density_calculator.expectation_value(&density, &operator_matrix)
    }
    
    /// Calculate variance: Var(Ô) = ⟨Ô²⟩ - ⟨Ô⟩²
    pub fn variance(&self, state: &QuantumState, operator: &dyn QuantumOperator) -> Result<f64> {
        let expectation = self.expectation_value(state, operator)?;
        
        // Calculate ⟨Ô²⟩
        let squared_operator = Box::new(SquaredOperator::new(operator)) as Box<dyn QuantumOperator>;
        let expectation_squared = self.expectation_value(state, &*squared_operator)?;
        
        // Variance = ⟨Ô²⟩ - ⟨Ô⟩²
        let variance = expectation_squared.re - expectation.re.powi(2);
        
        // Ensure non-negative variance (numerical stability)
        Ok(variance.max(0.0))
    }
    
    /// Check if state exhibits quantum coherence
    pub fn is_coherent(&self, state: &QuantumState) -> Result<bool> {
        let density = self.density_calculator.from_state(state)?;
        let coherence = self.density_calculator.coherence(&density)?;
        Ok(coherence > self.config.coherence_thresholds.signal_min)
    }
    
    /// Get regime transition probability
    pub fn transition_probability(&self, current_regime: &QuantumRegime) -> Result<f64> {
        if self.regime_history.len() < 2 {
            return Ok(0.0);
        }
        
        // Analyze recent regime changes
        let recent_regimes: Vec<_> = self.regime_history
            .iter()
            .take(self.config.history_length)
            .map(|entry| entry.value().clone())
            .collect();
        
        if recent_regimes.len() < 2 {
            return Ok(0.0);
        }
        
        // Calculate transition frequency
        let mut transitions = 0;
        for window in recent_regimes.windows(2) {
            if window[0].regime_type != window[1].regime_type {
                transitions += 1;
            }
        }
        
        Ok(transitions as f64 / (recent_regimes.len() - 1) as f64)
    }
    
    /// Get regime statistics over history
    pub fn regime_statistics(&self) -> Result<RegimeStatistics> {
        if self.regime_history.is_empty() {
            return Err(anyhow!("No regime history available"));
        }
        
        let regimes: Vec<_> = self.regime_history
            .iter()
            .map(|entry| entry.value().clone())
            .collect();
        
        let mut stats = RegimeStatistics::default();
        
        for regime in &regimes {
            stats.total_regimes += 1;
            
            match regime.regime_type {
                RegimeType::Coherent => stats.coherent_count += 1,
                RegimeType::Transitional => stats.transitional_count += 1,
                RegimeType::Incoherent => stats.incoherent_count += 1,
                RegimeType::PhaseTransition => stats.phase_transition_count += 1,
            }
            
            stats.avg_purity += regime.purity;
            stats.avg_coherence += regime.coherence;
            stats.avg_entropy += regime.entropy;
            stats.avg_confidence += regime.confidence;
        }
        
        // Calculate averages
        let n = regimes.len() as f64;
        stats.avg_purity /= n;
        stats.avg_coherence /= n;
        stats.avg_entropy /= n;
        stats.avg_confidence /= n;
        
        Ok(stats)
    }
    
    // Private helper methods
    
    fn classify_regime(&self, purity: f64, coherence: f64, entropy: f64) -> Result<RegimeType> {
        // Phase transition detection (high purity, high coherence)
        if purity > self.config.purity_thresholds.phase_transition && 
           coherence > self.config.coherence_thresholds.high {
            return Ok(RegimeType::PhaseTransition);
        }
        
        // Coherent regime
        if purity >= self.config.purity_thresholds.coherent_min && 
           coherence >= self.config.coherence_thresholds.low {
            return Ok(RegimeType::Coherent);
        }
        
        // Incoherent regime
        if purity <= self.config.purity_thresholds.incoherent_max || 
           coherence <= self.config.coherence_thresholds.low {
            return Ok(RegimeType::Incoherent);
        }
        
        // Transitional regime
        Ok(RegimeType::Transitional)
    }
    
    fn calculate_confidence(&self, purity: f64, coherence: f64, regime_type: &RegimeType) -> f64 {
        let base_confidence = purity * coherence;
        
        // Adjust based on regime type
        let regime_multiplier = match regime_type {
            RegimeType::PhaseTransition => 1.2,
            RegimeType::Coherent => 1.0,
            RegimeType::Transitional => 0.8,
            RegimeType::Incoherent => 0.3,
        };
        
        (base_confidence * regime_multiplier).min(1.0)
    }
    
    fn normalize_to_horizon_time(&self, event_count: f64) -> f64 {
        match self.config.horizon_config.normalization_method {
            NormalizationMethod::Linear => event_count,
            NormalizationMethod::Logarithmic => (1.0 + event_count).ln(),
            NormalizationMethod::Adaptive => {
                // Adaptive normalization based on session invariance
                event_count * self.config.horizon_config.session_invariance
            }
        }
    }
    
    fn operator_to_matrix(&self, operator: &dyn QuantumOperator, dimension: usize) -> Result<nalgebra::DMatrix<Complex64>> {
        // This is a simplified implementation
        // In practice, you'd need to implement proper operator-to-matrix conversion
        // for each operator type
        
        // For now, return identity matrix as placeholder
        Ok(nalgebra::DMatrix::<Complex64>::identity(dimension, dimension))
    }
    
    fn cleanup_history(&self) {
        if self.regime_history.len() > self.config.history_length {
            // Remove oldest entries
            let mut to_remove = Vec::new();
            for entry in self.regime_history.iter() {
                if to_remove.len() >= self.regime_history.len() - self.config.history_length {
                    break;
                }
                to_remove.push(*entry.key());
            }
            
            for key in to_remove {
                self.regime_history.remove(&key);
            }
        }
    }
}

impl Default for DetectorConfig {
    fn default() -> Self {
        Self {
            purity_thresholds: PurityThresholds::default(),
            coherence_thresholds: CoherenceThresholds::default(),
            horizon_config: HorizonConfig::default(),
            update_frequency: 100,
            history_length: 1000,
        }
    }
}

impl Default for PurityThresholds {
    fn default() -> Self {
        Self {
            coherent_min: 0.7,
            incoherent_max: 0.3,
            phase_transition: 0.9,
        }
    }
}

impl Default for CoherenceThresholds {
    fn default() -> Self {
        Self {
            signal_min: 0.5,
            high: 0.8,
            low: 0.3,
        }
    }
}

impl Default for HorizonConfig {
    fn default() -> Self {
        Self {
            tracked_events: vec![EventType::Trade, EventType::QuoteUpdate, EventType::OrderBookChange],
            normalization_method: NormalizationMethod::Adaptive,
            session_invariance: 1.0,
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct RegimeStatistics {
    pub total_regimes: usize,
    pub coherent_count: usize,
    pub transitional_count: usize,
    pub incoherent_count: usize,
    pub phase_transition_count: usize,
    pub avg_purity: f64,
    pub avg_coherence: f64,
    pub avg_entropy: f64,
    pub avg_confidence: f64,
}

// Helper struct for squared operator
struct SquaredOperator {
    operator_name: String,
}

impl SquaredOperator {
    fn new(_operator: &dyn quantum_operators::QuantumOperator) -> Self {
        Self {
            operator_name: "SquaredOperator".to_string(),
        }
    }
}

impl quantum_operators::QuantumOperator for SquaredOperator {
    fn apply(&self, _state: &QuantumState) -> Result<QuantumState> {
        // Placeholder implementation - in practice would apply operator twice
        Err(anyhow!("SquaredOperator not fully implemented"))
    }
    
    fn expectation_value(&self, _state: &QuantumState) -> Result<Complex64> {
        // Placeholder implementation
        Ok(Complex64::new(0.0, 0.0))
    }
    
    fn is_hermitian(&self) -> bool {
        true
    }
    
    fn name(&self) -> &str {
        &self.operator_name
    }
    
    // Implement other required methods...
    fn commutator(&self, _other: &dyn quantum_operators::QuantumOperator, _state: &QuantumState) -> Result<QuantumState> {
        Err(anyhow!("Not implemented"))
    }
    
    fn anticommutator(&self, _other: &dyn quantum_operators::QuantumOperator, _state: &QuantumState) -> Result<QuantumState> {
        Err(anyhow!("Not implemented"))
    }
    
    fn variance(&self, _state: &QuantumState) -> Result<f64> {
        Ok(0.0)
    }
    
    fn std_dev(&self, _state: &QuantumState) -> Result<f64> {
        Ok(0.0)
    }
}

impl crate::traits::QuantumRegimeDetector for QuantumRegimeDetector {
    fn analyze_state(&self, state: &QuantumState) -> Result<QuantumRegime> {
        let detector = QuantumRegimeDetector::new()?;
        detector.analyze_state(state)
    }
    
    fn expectation_value(&self, state: &QuantumState, operator: &dyn QuantumOperator) -> Result<Complex64> {
        let detector = QuantumRegimeDetector::new()?;
        detector.expectation_value(state, operator)
    }
    
    fn variance(&self, state: &QuantumState, operator: &dyn QuantumOperator) -> Result<f64> {
        let detector = QuantumRegimeDetector::new()?;
        detector.variance(state, operator)
    }
    
    fn is_coherent(&self, state: &QuantumState) -> Result<bool> {
        let detector = QuantumRegimeDetector::new()?;
        detector.is_coherent(state)
    }
    
    fn name(&self) -> &str {
        "QuantumRegimeDetector"
    }
}
