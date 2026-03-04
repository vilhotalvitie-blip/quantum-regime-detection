//! # Quantum Regime Detection
//! 
//! A quantum-inspired framework for market regime detection using density matrices,
//! event-horizon invariance, and Bra-Ket notation for expectation value calculations.
//! 
//! ## Core Concepts
//! 
//! - **Density Matrix**: ρ = |ψ⟩⟨ψ| for pure states, ρ = Σᵢ pᵢ|ψᵢ⟩⟨ψᵢ| for mixed states
//! - **Purity**: γ = tr(ρ²) measures regime coherence (0 = mixed, 1 = pure)
//! - **Event Horizon**: e_H replaces wall-clock time for session invariance
//! - **Expectation Values**: ⟨Ô⟩ = tr(ρÔ) for quantum observables
//! 
//! ## Quick Start
//! 
//! ```rust
//! use quantum_regime_detection::prelude::*;
//! use quantum_state::QuantumState;
//! 
//! // Create regime detector
//! let mut detector = QuantumRegimeDetector::new();
//! 
//! // Update with market state
//! let regime = detector.update(&market_state)?;
//! 
//! // Check regime purity
//! if regime.purity > 0.8 {
//!     println!("High coherence regime detected!");
//! }
//! ```

pub mod density;
pub mod regime;
pub mod signals;
pub mod horizon;
pub mod hamiltonian;
pub mod traits;

pub use density::DensityMatrixImpl;
pub use regime::{QuantumRegimeDetector, DetectorConfig, RegimeStatistics};
pub use signals::{QuantumSignalGenerator, SignalConfig};
pub use horizon::{EventHorizonTracker, SessionType};
pub use hamiltonian::{MarketHamiltonianImpl, HamiltonianConfig};
pub use traits::*;

/// Prelude for common imports
pub mod prelude {
    pub use crate::density::DensityMatrixImpl;
    pub use crate::regime::{QuantumRegimeDetector, DetectorConfig, RegimeStatistics};
    pub use crate::signals::{QuantumSignalGenerator, SignalConfig};
    pub use crate::horizon::{EventHorizonTracker, SessionType};
    pub use crate::hamiltonian::{MarketHamiltonianImpl, HamiltonianConfig};
    pub use crate::traits::*;
    
    pub use quantum_state::prelude::*;
    pub use quantum_operators::prelude::*;
    
    pub use nalgebra::{DMatrix, DVector};
    pub use num_complex::Complex64;
    pub use anyhow::Result;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::prelude::*;
    
    #[test]
    fn test_basic_regime_detection() -> Result<()> {
        let prices = vec![100.0, 100.5, 101.0, 101.5, 102.0];
        let volumes = vec![50.0, 100.0, 200.0, 100.0, 50.0];
        let state = QuantumState::from_distribution(&prices, &volumes)?;
        
        let detector = QuantumRegimeDetector::new()?;
        let regime = detector.analyze_state(&state)?;
        
        assert!(regime.purity >= 0.0 && regime.purity <= 1.0);
        Ok(())
    }
}
