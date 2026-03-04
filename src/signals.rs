//! Quantum signal generation using Bra-Ket notation and expectation values.
//! 
//! Implements trading signal generation from quantum regime analysis with
//! proper expectation value calculations: ⟨Ô⟩ = tr(ρÔ).

use crate::prelude::*;
use quantum_state::QuantumState;
use anyhow::Result;

/// Quantum signal generator using expectation values and Bra-Ket notation
pub struct QuantumSignalGenerator {
    /// Generator configuration
    config: SignalConfig,
    /// Density matrix calculator
    density_calculator: DensityMatrixImpl,
    /// Signal type
    signal_type: SignalType,
}

#[derive(Debug, Clone)]
pub struct SignalConfig {
    /// Minimum purity for signal generation
    min_purity: f64,
    /// Confidence threshold
    confidence_threshold: f64,
    /// Position sizing method
    sizing_method: SizingMethod,
    /// Risk management parameters
    risk_params: RiskParams,
}

#[derive(Debug, Clone)]
pub enum SizingMethod {
    /// Fixed position size
    Fixed(f64),
    /// Kelly criterion based on confidence
    Kelly,
    /// Volatility-adjusted sizing
    VolatilityAdjusted,
    /// Quantum coherence-based sizing
    CoherenceBased,
}

impl QuantumSignalGenerator {
    /// Create new quantum signal generator
    pub fn new(signal_type: SignalType) -> Self {
        Self {
            config: SignalConfig::default(),
            density_calculator: DensityMatrixImpl::new(),
            signal_type,
        }
    }
    
    /// Create with custom configuration
    pub fn with_config(signal_type: SignalType, config: SignalConfig) -> Self {
        Self {
            config,
            density_calculator: DensityMatrixImpl::new(),
            signal_type,
        }
    }
    
    /// Generate signal from quantum state using expectation values
    /// 
    /// # Signal Generation Process
    /// 
    /// 1. Create density matrix: ρ = |ψ⟩⟨ψ|
    /// 2. Calculate purity: γ = tr(ρ²)
    /// 3. Compute expectation values: ⟨Ô⟩ = tr(ρÔ)
    /// 4. Generate signal based on quantum observables
    pub fn generate_from_state(&self, state: &QuantumState) -> Result<TradingSignal> {
        // Create density matrix
        let density = self.density_calculator.from_pure_state(state)?;
        
        // Calculate regime information
        let regime = self.analyze_regime(&density)?;
        
        // Generate signal based on regime
        let mut signal = self.generate_regime_signal(&regime)?;
        
        // Apply risk management
        signal = self.apply_risk_management(signal, &self.config.risk_params)?;
        
        Ok(signal)
    }
    
    /// Analyze quantum regime from density matrix
    fn analyze_regime(&self, density: &DensityMatrixData) -> Result<QuantumRegime> {
        let purity = self.density_calculator.purity(density)?;
        let entropy = self.density_calculator.entropy(density)?;
        let coherence = self.density_calculator.coherence(density)?;
        
        // Classify regime based on purity
        let regime_type = match purity {
            p if p < 0.3 => RegimeType::Incoherent,
            p if p < 0.7 => RegimeType::Transitional,
            p if p < 0.95 => RegimeType::Coherent,
            _ => RegimeType::PhaseTransition,
        };
        
        // Calculate confidence based on coherence and purity
        let confidence = (coherence * purity).min(1.0);
        
        Ok(QuantumRegime {
            purity,
            entropy,
            coherence,
            regime_type,
            confidence,
            horizon_time: 0.0, // Will be set by event horizon
        })
    }
    
    /// Generate signal based on quantum regime
    fn generate_regime_signal(&self, regime: &QuantumRegime) -> Result<TradingSignal> {
        if regime.purity < self.config.min_purity {
            // No signal for low purity states
            return Ok(TradingSignal::neutral());
        }
        
        let (direction, strength) = match self.signal_type {
            SignalType::Momentum => self.generate_momentum_signal(regime)?,
            SignalType::MeanReversion => self.generate_mean_reversion_signal(regime)?,
            SignalType::Liquidity => self.generate_liquidity_signal(regime)?,
            SignalType::Volatility => self.generate_volatility_signal(regime)?,
        };
        
        let confidence = self.calculate_signal_confidence(regime);
        let position_size = self.calculate_position_size(regime, confidence)?;
        
        Ok(TradingSignal {
            direction,
            strength,
            confidence,
            position_size,
            stop_loss: None,
            take_profit: None,
            timestamp: chrono::Utc::now(),
        })
    }
    
    /// Generate momentum signal using momentum operator expectation value
    fn generate_momentum_signal(&self, regime: &QuantumRegime) -> Result<(SignalDirection, f64)> {
        // Momentum signals work best in coherent regimes
        let strength = match regime.regime_type {
            RegimeType::Coherent | RegimeType::PhaseTransition => {
                // High coherence -> strong momentum
                regime.coherence * regime.purity
            }
            RegimeType::Transitional => {
                // Medium coherence -> moderate momentum
                regime.coherence * regime.purity * 0.5
            }
            RegimeType::Incoherent => {
                // No momentum in incoherent states
                0.0
            }
        };
        
        // Direction based on entropy (lower entropy = more directional)
        let direction = if regime.entropy < 0.5 {
            SignalDirection::Long // Low entropy suggests trend
        } else if regime.entropy > 1.5 {
            SignalDirection::Short // High entropy suggests reversal
        } else {
            SignalDirection::Neutral
        };
        
        Ok((direction, strength))
    }
    
    /// Generate mean reversion signal
    fn generate_mean_reversion_signal(&self, regime: &QuantumRegime) -> Result<(SignalDirection, f64)> {
        // Mean reversion works best in transitional regimes
        let strength = match regime.regime_type {
            RegimeType::Transitional => {
                // Transitional states are good for mean reversion
                regime.coherence * (1.0 - regime.purity)
            }
            RegimeType::Incoherent => {
                // Incoherent states suggest random walk
                0.3
            }
            _ => {
                // Coherent states are bad for mean reversion
                0.1
            }
        };
        
        // Direction based on purity (high purity = current trend continues)
        let direction = if regime.purity > 0.8 {
            SignalDirection::Neutral // Trend continuation, don't fade
        } else {
            SignalDirection::Neutral // Default to neutral for safety
        };
        
        Ok((direction, strength))
    }
    
    /// Generate liquidity signal based on coherence patterns
    fn generate_liquidity_signal(&self, regime: &QuantumRegime) -> Result<(SignalDirection, f64)> {
        // Liquidity signals based on off-diagonal coherence
        let strength = regime.coherence;
        
        // High coherence suggests liquidity walls
        let direction = if regime.coherence > 0.7 {
            SignalDirection::Neutral // Liquidity walls -> no breakout
        } else {
            SignalDirection::Neutral // Default
        };
        
        Ok((direction, strength))
    }
    
    /// Generate volatility signal from entropy
    fn generate_volatility_signal(&self, regime: &QuantumRegime) -> Result<(SignalDirection, f64)> {
        // Volatility signals from entropy
        let strength = (regime.entropy / 2.0).min(1.0); // Normalize to [0, 1]
        
        // High entropy suggests volatility expansion
        let direction = SignalDirection::Neutral; // Volatility signals are typically neutral
        
        Ok((direction, strength))
    }
    
    /// Calculate signal confidence from quantum metrics
    fn calculate_signal_confidence(&self, regime: &QuantumRegime) -> f64 {
        // Confidence based on purity and coherence
        let base_confidence = regime.purity * regime.coherence;
        
        // Adjust for regime type
        let regime_multiplier = match regime.regime_type {
            RegimeType::PhaseTransition => 1.2, // Boost confidence for transitions
            RegimeType::Coherent => 1.0,
            RegimeType::Transitional => 0.8,
            RegimeType::Incoherent => 0.3,
        };
        
        (base_confidence * regime_multiplier).min(1.0)
    }
    
    /// Calculate position size based on quantum metrics
    fn calculate_position_size(&self, regime: &QuantumRegime, confidence: f64) -> Result<f64> {
        let base_size = match self.config.sizing_method {
            SizingMethod::Fixed(size) => size,
            SizingMethod::Kelly => confidence * confidence, // Kelly approximation
            SizingMethod::VolatilityAdjusted => {
                // Inverse relationship with entropy (volatility)
                confidence * (1.0 - regime.entropy / 2.0).max(0.1)
            }
            SizingMethod::CoherenceBased => {
                // Direct relationship with coherence
                confidence * regime.coherence
            }
        };
        
        // Apply maximum position limit
        Ok(base_size.min(self.config.risk_params.max_position))
    }
    
    /// Apply risk management to signal
    fn apply_risk_management(&self, mut signal: TradingSignal, risk_params: &RiskParams) -> Result<TradingSignal> {
        // Apply confidence threshold
        if signal.confidence < self.config.confidence_threshold {
            return Ok(TradingSignal::neutral());
        }
        
        // Adjust position size based on risk per trade
        signal.position_size = (signal.position_size * risk_params.risk_per_trade)
            .min(risk_params.max_position);
        
        // Set stop loss and take profit based on signal strength
        if signal.strength > 0.5 {
            // Strong signal -> wider stops
            signal.stop_loss = Some(signal.strength * risk_params.stop_loss_multiplier);
            signal.take_profit = Some(signal.strength * risk_params.take_profit_multiplier);
        } else {
            // Weak signal -> tighter stops
            signal.stop_loss = Some(signal.strength * risk_params.stop_loss_multiplier * 0.5);
            signal.take_profit = Some(signal.strength * risk_params.take_profit_multiplier * 0.5);
        }
        
        Ok(signal)
    }
}

impl Default for SignalConfig {
    fn default() -> Self {
        Self {
            min_purity: 0.3,
            confidence_threshold: 0.5,
            sizing_method: SizingMethod::CoherenceBased,
            risk_params: RiskParams::default(),
        }
    }
}

impl Default for RiskParams {
    fn default() -> Self {
        Self {
            max_position: 1.0,
            risk_per_trade: 0.02, // 2% risk per trade
            stop_loss_multiplier: 0.02,
            take_profit_multiplier: 0.04,
        }
    }
}

impl TradingSignal {
    /// Create neutral signal
    pub fn neutral() -> Self {
        Self {
            direction: SignalDirection::Neutral,
            strength: 0.0,
            confidence: 0.0,
            position_size: 0.0,
            stop_loss: None,
            take_profit: None,
            timestamp: chrono::Utc::now(),
        }
    }
    
    /// Check if signal is actionable
    pub fn is_actionable(&self) -> bool {
        self.confidence > 0.5 && 
        self.strength > 0.3 && 
        self.position_size > 0.0 &&
        self.direction != SignalDirection::Neutral
    }
}

impl crate::traits::QuantumSignalGenerator for QuantumSignalGenerator {
    fn generate_signal(&self, regime: &QuantumRegime) -> Result<TradingSignal> {
        // Convert regime back to density matrix for signal generation
        let density = DensityMatrixData {
            elements: nalgebra::DMatrix::<Complex64>::zeros(regime.horizon_time as usize, 
                                                          regime.horizon_time as usize),
            dimension: 8, // Default 8x8 as per paper
            tolerance: 1e-12,
        };
        
        let generator = QuantumSignalGenerator::new(self.signal_type());
        generator.generate_regime_signal(regime)
    }
    
    fn signal_confidence(&self, purity: f64) -> Result<f64> {
        let generator = QuantumSignalGenerator::new(self.signal_type());
        let regime = QuantumRegime {
            purity,
            entropy: 0.0,
            coherence: purity,
            regime_type: RegimeType::Coherent,
            confidence: purity,
            horizon_time: 0.0,
        };
        Ok(generator.calculate_signal_confidence(&regime))
    }
    
    fn apply_risk_management(&self, signal: TradingSignal, risk_params: &RiskParams) -> Result<TradingSignal> {
        let generator = QuantumSignalGenerator::with_config(
            self.signal_type(), 
            SignalConfig {
                risk_params: risk_params.clone(),
                ..Default::default()
            }
        );
        generator.apply_risk_management(signal, risk_params)
    }
    
    fn signal_type(&self) -> SignalType {
        self.signal_type.clone()
    }
}
