//! Integration tests for quantum regime detection system
//! 
//! Tests the complete workflow from market data to trading signals
//! with proper validation of quantum mechanical principles.

use quantum_regime_detection::prelude::*;
use quantum_state::QuantumState;
use quantum_operators::{MomentumOperator, PositionOperator};
use num_complex::Complex64;
use anyhow::Result;

#[test]
fn test_complete_regime_detection_workflow() -> Result<()> {
    // Create detector
    let detector = QuantumRegimeDetector::new()?;
    
    // Create market state
    let prices = vec![100.0, 100.25, 100.5, 100.75, 101.0, 101.25, 101.5, 101.75];
    let volumes = vec![50.0, 100.0, 200.0, 400.0, 400.0, 200.0, 100.0, 50.0];
    let state = QuantumState::from_distribution(&prices, &volumes)?;
    
    // Analyze regime
    let regime = detector.analyze_state(&state)?;
    
    // Validate quantum properties
    assert!(regime.purity >= 0.0 && regime.purity <= 1.0);
    assert!(regime.coherence >= 0.0 && regime.coherence <= 1.0);
    assert!(regime.confidence >= 0.0 && regime.confidence <= 1.0);
    assert!(regime.entropy >= 0.0);
    
    // Test regime classification
    match regime.regime_type {
        RegimeType::Coherent | RegimeType::PhaseTransition => {
            assert!(regime.purity > 0.7);
            assert!(regime.coherence > 0.5);
        }
        RegimeType::Incoherent => {
            assert!(regime.purity < 0.3);
        }
        RegimeType::Transitional => {
            assert!(regime.purity >= 0.3 && regime.purity < 0.7);
        }
    }
    
    println!("Regime: {:?}, Purity: {:.3}, Coherence: {:.3}, Entropy: {:.3}",
             regime.regime_type, regime.purity, regime.coherence, regime.entropy);
    
    Ok(())
}

#[test]
fn test_density_matrix_properties() -> Result<()> {
    let density_calc = DensityMatrix::new();
    
    // Create pure state
    let prices = vec![100.0, 101.0, 102.0];
    let amplitudes = vec![
        Complex64::new(1.0/3.0_f64.sqrt(), 0.0),
        Complex64::new(1.0/3.0_f64.sqrt(), 0.0),
        Complex64::new(1.0/3.0_f64.sqrt(), 0.0),
    ];
    let state = QuantumState::new(prices, amplitudes)?;
    
    // Create density matrix
    let density = density_calc.from_pure_state(&state)?;
    
    // Test physical validity
    assert!(density_calc.is_valid(&density)?);
    
    // Test purity (should be 1 for pure state)
    let purity = density_calc.purity(&density)?;
    assert!((purity - 1.0).abs() < 1e-10);
    
    // Test entropy (should be 0 for pure state)
    let entropy = density_calc.entropy(&density)?;
    assert!(entropy < 1e-10);
    
    // Test coherence
    let coherence = density_calc.coherence(&density)?;
    assert!(coherence >= 0.0 && coherence <= 1.0);
    
    Ok(())
}

#[test]
fn test_mixed_state_density_matrix() -> Result<()> {
    let density_calc = DensityMatrix::new();
    
    // Create two pure states
    let prices = vec![100.0, 101.0, 102.0];
    
    let amplitudes1 = vec![
        Complex64::new(1.0, 0.0),
        Complex64::new(0.0, 0.0),
        Complex64::new(0.0, 0.0),
    ];
    let state1 = QuantumState::new(prices.clone(), amplitudes1)?;
    
    let amplitudes2 = vec![
        Complex64::new(0.0, 0.0),
        Complex64::new(1.0, 0.0),
        Complex64::new(0.0, 0.0),
    ];
    let state2 = QuantumState::new(prices, amplitudes2)?;
    
    // Create mixed state: ρ = 0.7|ψ₁⟩⟨ψ₁| + 0.3|ψ₂⟩⟨ψ₂|
    let states = vec![&state1, &state2];
    let probabilities = vec![0.7, 0.3];
    let density = density_calc.from_mixed_state(&states, &probabilities)?;
    
    // Test physical validity
    assert!(density_calc.is_valid(&density)?);
    
    // Test purity (should be < 1 for mixed state)
    let purity = density_calc.purity(&density)?;
    assert!(purity < 1.0);
    assert!(purity > 0.0);
    
    // Test entropy (should be > 0 for mixed state)
    let entropy = density_calc.entropy(&density)?;
    assert!(entropy > 0.0);
    
    println!("Mixed state - Purity: {:.3}, Entropy: {:.3}", purity, entropy);
    
    Ok(())
}

#[test]
fn test_expectation_value_calculations() -> Result<()> {
    let detector = QuantumRegimeDetector::new()?;
    
    // Create state
    let prices = vec![100.0, 101.0, 102.0, 103.0, 104.0];
    let volumes = vec![100.0, 200.0, 300.0, 200.0, 100.0];
    let state = QuantumState::from_distribution(&prices, &volumes)?;
    
    // Test position operator
    let position_op = PositionOperator::new();
    let position_exp = detector.expectation_value(&state, &position_op)?;
    
    // Expectation value should be real for Hermitian operators
    assert!(position_exp.im.abs() < 1e-10);
    
    // Should be close to weighted average price
    let weighted_price: f64 = prices.iter().zip(volumes.iter())
        .map(|(p, v)| p * v)
        .sum::<f64>() / volumes.iter().sum::<f64>();
    assert!((position_exp.re - weighted_price).abs() < 1.0);
    
    // Test variance calculation
    let variance = detector.variance(&state, &position_op)?;
    assert!(variance >= 0.0);
    
    // Test standard deviation
    let std_dev = detector.std_dev(&state, &position_op)?;
    assert!((std_dev - variance.sqrt()).abs() < 1e-10);
    
    println!("Position: {:.2}, Variance: {:.4}, Std Dev: {:.4}",
             position_exp.re, variance, std_dev);
    
    Ok(())
}

#[test]
fn test_momentum_operator_expectation() -> Result<()> {
    let detector = QuantumRegimeDetector::new()?;
    
    // Create state with momentum
    let prices = vec![100.0, 100.5, 101.0, 101.5, 102.0];
    let volumes = vec![50.0, 100.0, 200.0, 100.0, 50.0];
    let state = QuantumState::from_distribution(&prices, &volumes)?;
    
    // Test momentum operator
    let momentum_op = MomentumOperator::new(1.0);
    let momentum_exp = detector.expectation_value(&state, &momentum_op)?;
    
    // Momentum expectation should be real
    assert!(momentum_exp.im.abs() < 1e-10);
    
    // Test variance
    let momentum_var = detector.variance(&state, &momentum_op)?;
    assert!(momentum_var >= 0.0);
    
    println!("Momentum: {:.6}, Variance: {:.6}", momentum_exp.re, momentum_var);
    
    Ok(())
}

#[test]
fn test_signal_generation() -> Result<()> {
    // Test different signal types
    let signal_types = vec![
        SignalType::Momentum,
        SignalType::MeanReversion,
        SignalType::Liquidity,
        SignalType::Volatility,
    ];
    
    // Create coherent state
    let prices = vec![100.0, 100.25, 100.5, 100.75, 101.0];
    let volumes = vec![100.0, 200.0, 400.0, 200.0, 100.0];
    let state = QuantumState::from_distribution(&prices, &volumes)?;
    
    for signal_type in signal_types {
        let signal_gen = QuantumSignalGenerator::new(signal_type.clone());
        let signal = signal_gen.generate_from_state(&state)?;
        
        // Validate signal properties
        assert!(signal.strength >= 0.0 && signal.strength <= 1.0);
        assert!(signal.confidence >= 0.0 && signal.confidence <= 1.0);
        assert!(signal.position_size >= 0.0);
        
        println!("{:?} - Strength: {:.3}, Confidence: {:.3}, Size: {:.3}",
                 signal_type, signal.strength, signal.confidence, signal.position_size);
    }
    
    Ok(())
}

#[test]
fn test_event_horizon_normalization() -> Result<()> {
    let mut horizon_tracker = EventHorizonTracker::new(HorizonConfig::default());
    
    // Simulate events
    let events = vec![
        EventType::Trade,
        EventType::QuoteUpdate,
        EventType::OrderBookChange,
        EventType::Trade,
        EventType::MarketEvent,
    ];
    
    let mut event_count = 0;
    for event_type in events {
        let state = horizon_tracker.update_event(event_type)?;
        event_count += 1;
        
        assert_eq!(state.event_count, event_count);
        assert!(state.normalization_factor > 0.0);
    }
    
    // Test event velocity
    let price_change = 0.5;
    let velocity = horizon_tracker.event_velocity(price_change)?;
    assert!(velocity > 0.0);
    
    // Test normalization
    let value = 100.0;
    let normalized = horizon_tracker.normalize_to_horizon(value)?;
    assert!(normalized > 0.0 && normalized <= value);
    
    println!("Event velocity: {:.6}, Normalized value: {:.3}",
             velocity, normalized);
    
    Ok(())
}

#[test]
fn test_market_hamiltonian_construction() -> Result<()> {
    let hamiltonian_builder = MarketHamiltonianImpl::new();
    
    // Create market state
    let prices = vec![100.0, 100.5, 101.0, 101.5, 102.0];
    let volumes = vec![100.0, 200.0, 300.0, 200.0, 100.0];
    
    let market_state = MarketState {
        prices: prices.clone(),
        gofi: 0.1,  // Slight buying pressure
        effective_mass: 1000.0,
        volumes: volumes.clone(),
        horizon: EventHorizonState {
            event_count: 100,
            event_weights: dashmap::DashMap::new(),
            normalization_factor: 1.0,
            last_update: chrono::Utc::now(),
        },
    };
    
    // Build Hamiltonian
    let hamiltonian = hamiltonian_builder.build_hamiltonian(&market_state)?;
    
    // Test Hamiltonian properties
    assert!(hamiltonian.is_hermitian());
    
    // Test energy calculation
    let state = QuantumState::from_distribution(&prices, &volumes)?;
    let energy = hamiltonian.expectation_value(&state)?;
    
    // Energy should be real
    assert!(energy.im.abs() < 1e-10);
    
    // Test individual components
    let kinetic = hamiltonian_builder.kinetic_term(0.1, 1000.0)?;
    assert!(kinetic >= 0.0);
    
    let potential = hamiltonian_builder.potential_term(&volumes)?;
    assert!(potential.is_finite());
    
    let coupling = hamiltonian_builder.coupling_strength(0.1, 1000.0)?;
    assert!(coupling > 0.0);
    
    println!("Energy: {:.3}, Kinetic: {:.6}, Potential: {:.3}, Coupling: {:.3}",
             energy.re, kinetic, potential, coupling);
    
    Ok(())
}

#[test]
fn test_regime_statistics() -> Result<()> {
    let detector = QuantumRegimeDetector::new()?;
    
    // Generate multiple regimes
    let price_levels = vec![100.0, 100.5, 101.0, 101.5, 102.0];
    
    for i in 0..10 {
        // Create different volume distributions
        let volumes: Vec<f64> = price_levels.iter()
            .map(|&p| {
                // Create different patterns
                match i % 4 {
                    0 => (p - 100.0) * 100.0 + 100.0,  // Trending
                    1 => 200.0 - (p - 100.0).abs() * 50.0,  // Mean reversion
                    2 => 100.0 + (i as f64 * 10.0),  // Random
                    _ => 150.0,  // Uniform
                }
            })
            .collect();
        
        let state = QuantumState::from_distribution(&price_levels, &volumes)?;
        let _regime = detector.analyze_state(&state)?;
    }
    
    // Get statistics
    let stats = detector.regime_statistics()?;
    
    assert!(stats.total_regimes > 0);
    assert!(stats.avg_purity >= 0.0 && stats.avg_purity <= 1.0);
    assert!(stats.avg_coherence >= 0.0 && stats.avg_coherence <= 1.0);
    assert!(stats.avg_entropy >= 0.0);
    assert!(stats.avg_confidence >= 0.0 && stats.avg_confidence <= 1.0);
    
    println!("Regime Statistics:");
    println!("  Total: {}", stats.total_regimes);
    println!("  Coherent: {} ({:.1}%)", stats.coherent_count,
             stats.coherent_count as f64 / stats.total_regimes as f64 * 100.0);
    println!("  Transitional: {} ({:.1}%)", stats.transitional_count,
             stats.transitional_count as f64 / stats.total_regimes as f64 * 100.0);
    println!("  Incoherent: {} ({:.1}%)", stats.incoherent_count,
             stats.incoherent_count as f64 / stats.total_regimes as f64 * 100.0);
    println!("  Phase Transitions: {} ({:.1}%)", stats.phase_transition_count,
             stats.phase_transition_count as f64 / stats.total_regimes as f64 * 100.0);
    println!("  Avg Purity: {:.3}", stats.avg_purity);
    println!("  Avg Coherence: {:.3}", stats.avg_coherence);
    println!("  Avg Entropy: {:.3}", stats.avg_entropy);
    println!("  Avg Confidence: {:.3}", stats.avg_confidence);
    
    Ok(())
}

#[test]
fn test_numerical_stability() -> Result<()> {
    let density_calc = DensityMatrix::with_tolerance(1e-15);
    
    // Test with very small amplitudes
    let prices = vec![100.0, 101.0, 102.0];
    let amplitudes = vec![
        Complex64::new(1e-10, 0.0),
        Complex64::new(1e-10, 0.0),
        Complex64::new(1e-10, 0.0),
    ];
    let state = QuantumState::new(prices, amplitudes)?;
    
    // Should handle small numbers gracefully
    let density = density_calc.from_pure_state(&state)?;
    assert!(density_calc.is_valid(&density)?);
    
    // Test with very large amplitudes
    let large_amplitudes = vec![
        Complex64::new(1e10, 0.0),
        Complex64::new(1e10, 0.0),
        Complex64::new(1e10, 0.0),
    ];
    let large_state = QuantumState::new(prices, large_amplitudes)?;
    
    let large_density = density_calc.from_pure_state(&large_state)?;
    assert!(density_calc.is_valid(&large_density)?);
    
    // Test normalization
    let normalized_density = density_calc.decohere(&density, 0.1)?;
    assert!(density_calc.is_valid(&normalized_density)?);
    
    println!("Numerical stability tests passed");
    
    Ok(())
}

#[test]
fn test_trait_object_flexibility() -> Result<()> {
    // Test that trait objects work correctly
    let detector: Box<dyn QuantumRegimeDetector> = Box::new(QuantumRegimeDetector::new()?);
    let density_calc: Box<dyn DensityMatrix> = Box::new(DensityMatrix::new());
    
    // Create state
    let prices = vec![100.0, 101.0, 102.0];
    let volumes = vec![100.0, 200.0, 100.0];
    let state = QuantumState::from_distribution(&prices, &volumes)?;
    
    // Test through trait objects
    let regime = detector.analyze_state(&state)?;
    assert!(regime.purity >= 0.0 && regime.purity <= 1.0);
    
    let density = density_calc.from_state(&state)?;
    let purity = density_calc.purity(&density)?;
    assert!(purity >= 0.0 && purity <= 1.0);
    
    println!("Trait object flexibility test passed");
    
    Ok(())
}
