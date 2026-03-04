//! Quantum regime detection traits using trait objects for flexibility.
//! 
//! These traits define the interface for quantum-inspired regime detection
//! with proper Bra-Ket notation and expectation value calculations.

use quantum_state::QuantumState;
use quantum_operators::QuantumOperator;
use num_complex::Complex64;
use anyhow::Result;

/// Core trait for quantum regime detection using density matrices
pub trait QuantumRegimeDetector: Send + Sync {
    /// Analyze a quantum state and return regime information
    /// 
    /// Calculates purity: γ = tr(ρ²) where ρ = |ψ⟩⟨ψ|
    fn analyze_state(&self, state: &QuantumState) -> Result<QuantumRegime>;
    
    /// Calculate expectation value: ⟨Ô⟩ = tr(ρÔ)
    fn expectation_value(&self, state: &QuantumState, operator: &dyn QuantumOperator) -> Result<Complex64>;
    
    /// Calculate variance: Var(Ô) = ⟨Ô²⟩ - ⟨Ô⟩²
    fn variance(&self, state: &QuantumState, operator: &dyn QuantumOperator) -> Result<f64>;
    
    /// Check if state exhibits quantum coherence
    fn is_coherent(&self, state: &QuantumState) -> Result<bool>;
    
    /// Get detector name for identification
    fn name(&self) -> &str;
}

/// Trait for density matrix operations with numerical stability
pub trait DensityMatrix: Send + Sync {
    /// Create density matrix from quantum state: ρ = |ψ⟩⟨ψ|
    fn from_state(&self, state: &QuantumState) -> Result<DensityMatrixData>;
    
    /// Calculate purity: γ = tr(ρ²)
    fn purity(&self, density: &DensityMatrixData) -> Result<f64>;
    
    /// Calculate von Neumann entropy: S = -tr(ρ ln ρ)
    fn entropy(&self, density: &DensityMatrixData) -> Result<f64>;
    
    /// Check if density matrix is physically valid
    fn is_valid(&self, density: &DensityMatrixData) -> Result<bool>;
    
    /// Apply decoherence to mixed state
    fn decohere(&self, density: &DensityMatrixData, rate: f64) -> Result<DensityMatrixData>;
    
    /// Calculate coherence measure based on off-diagonal elements
    fn coherence(&self, density: &DensityMatrixData) -> Result<f64>;
    
    /// Calculate expectation value: ⟨Ô⟩ = tr(ρÔ)
    fn expectation_value(&self, density: &DensityMatrixData, operator_matrix: &nalgebra::DMatrix<Complex64>) -> Result<Complex64>;
}

/// Trait for event-horizon based time evolution
pub trait EventHorizon: Send + Sync {
    /// Update event count and recalculate horizon
    fn update_event(&mut self, event_type: EventType) -> Result<EventHorizonState>;
    
    /// Calculate event-velocity: dP/de_H
    fn event_velocity(&self, price_change: f64) -> Result<f64>;
    
    /// Normalize to event-horizon time
    fn normalize_to_horizon(&self, value: f64) -> Result<f64>;
    
    /// Get current horizon state
    fn current_horizon(&self) -> &EventHorizonState;
}

/// Trait for market Hamiltonian construction
pub trait MarketHamiltonian: Send + Sync {
    /// Build Hamiltonian: Ĥ = T̂ + V̂ + g(σ_GOFI ⊗ σ_V)
    fn build_hamiltonian(&self, market_state: &MarketState) -> Result<Box<dyn QuantumOperator>>;
    
    /// Calculate kinetic energy term: T̂ = Π̂²/(2m_eff)
    fn kinetic_term(&self, momentum: f64, mass: f64) -> Result<f64>;
    
    /// Calculate potential energy from LOB depth
    fn potential_term(&self, lob_depth: &[f64]) -> Result<f64>;
    
    /// Calculate interaction coupling strength
    fn coupling_strength(&self, gofi: f64, volume: f64) -> Result<f64>;
}

/// Trait for signal generation from quantum states
pub trait QuantumSignalGenerator: Send + Sync {
    /// Generate trading signal from quantum analysis
    fn generate_signal(&self, regime: &QuantumRegime) -> Result<TradingSignal>;
    
    /// Calculate signal confidence from state purity
    fn signal_confidence(&self, purity: f64) -> Result<f64>;
    
    /// Apply risk management to signal
    fn apply_risk_management(&self, signal: TradingSignal, risk_params: &RiskParams) -> Result<TradingSignal>;
    
    /// Get signal generator type
    fn signal_type(&self) -> SignalType;
}

// Supporting data structures

#[derive(Debug, Clone)]
pub struct DensityMatrixData {
    /// Matrix elements ρ_ij
    pub elements: nalgebra::DMatrix<Complex64>,
    /// Dimension of Hilbert space
    pub dimension: usize,
    /// Numerical tolerance for validity checks
    pub tolerance: f64,
}

#[derive(Debug, Clone)]
pub struct QuantumRegime {
    /// Purity γ = tr(ρ²)
    pub purity: f64,
    /// Entropy S = -tr(ρ ln ρ)
    pub entropy: f64,
    /// Coherence measure
    pub coherence: f64,
    /// Regime classification
    pub regime_type: RegimeType,
    /// Confidence in classification
    pub confidence: f64,
    /// Event horizon normalized time
    pub horizon_time: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub enum RegimeType {
    /// Mixed state, high entropy (γ → 0)
    Incoherent,
    /// Partially coherent (0 < γ < 1)
    Transitional,
    /// Pure state, low entropy (γ → 1)
    Coherent,
    /// Phase transition detected
    PhaseTransition,
}

#[derive(Debug, Clone)]
pub struct EventHorizonState {
    /// Current event count e_H
    pub event_count: u64,
    /// Event types and their weights
    pub event_weights: dashmap::DashMap<EventType, f64>,
    /// Normalization factor for session invariance
    pub normalization_factor: f64,
    /// Last update timestamp
    pub last_update: chrono::DateTime<chrono::Utc>,
}

#[derive(Debug, Clone, Hash, Eq, PartialEq)]
pub enum EventType {
    Trade,
    QuoteUpdate,
    OrderBookChange,
    MarketEvent,
}

#[derive(Debug, Clone)]
pub struct MarketState {
    /// Current price levels
    pub prices: Vec<f64>,
    /// Order flow imbalance (GOFI)
    pub gofi: f64,
    /// Effective market mass from LOB depth
    pub effective_mass: f64,
    /// Volume at each price level
    pub volumes: Vec<f64>,
    /// Event horizon state
    pub horizon: EventHorizonState,
}

#[derive(Debug, Clone)]
pub struct TradingSignal {
    /// Signal direction
    pub direction: SignalDirection,
    /// Signal strength (0-1)
    pub strength: f64,
    /// Confidence level (0-1)
    pub confidence: f64,
    /// Recommended position size
    pub position_size: f64,
    /// Stop loss level
    pub stop_loss: Option<f64>,
    /// Take profit level
    pub take_profit: Option<f64>,
    /// Signal timestamp
    pub timestamp: chrono::DateTime<chrono::Utc>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum SignalDirection {
    Long,
    Short,
    Neutral,
}

#[derive(Debug, Clone)]
pub enum SignalType {
    Momentum,
    MeanReversion,
    Liquidity,
    Volatility,
}

#[derive(Debug, Clone)]
pub struct RiskParams {
    /// Maximum position size
    pub max_position: f64,
    /// Risk per trade (0-1)
    pub risk_per_trade: f64,
    /// Stop loss multiplier
    pub stop_loss_multiplier: f64,
    /// Take profit multiplier
    pub take_profit_multiplier: f64,
}
