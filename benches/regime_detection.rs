//! Performance benchmarks for quantum regime detection
//! 
//! Measures latency and throughput for real-time trading applications

use criterion::{black_box, criterion_group, criterion_main, Criterion};
use quantum_regime_detection::prelude::*;
use quantum_state::QuantumState;
use quantum_operators::{MomentumOperator, PositionOperator};
use num_complex::Complex64;
use anyhow::Result;

fn create_test_state(size: usize) -> Result<QuantumState> {
    let prices: Vec<f64> = (0..size).map(|i| 100.0 + i as f64 * 0.25).collect();
    let volumes: Vec<f64> = (0..size).map(|i| {
        // Create a realistic volume profile
        let center = size as f64 / 2.0;
        let distance = (i as f64 - center).abs();
        (100.0 * (-distance / 10.0).exp()).max(10.0)
    }).collect();
    
    Ok(QuantumState::from_distribution(&prices, &volumes)?)
}

fn bench_regime_detection(c: &mut Criterion) {
    let detector = QuantumRegimeDetector::new().unwrap();
    let state = create_test_state(100).unwrap();
    
    c.bench_function("regime_detection_100", |b| {
        b.iter(|| {
            black_box(detector.analyze_state(black_box(&state)).unwrap())
        })
    });
    
    // Test different state sizes
    for size in [10, 50, 100, 500, 1000].iter() {
        let state = create_test_state(*size).unwrap();
        
        c.bench_function(&format!("regime_detection_{}", size), |b| {
            b.iter(|| {
                black_box(detector.analyze_state(black_box(&state)).unwrap())
            })
        });
    }
}

fn bench_density_matrix_operations(c: &mut Criterion) {
    let density_calc = DensityMatrix::new();
    let state = create_test_state(100).unwrap();
    let density = density_calc.from_pure_state(&state).unwrap();
    
    c.bench_function("density_matrix_creation", |b| {
        b.iter(|| {
            black_box(density_calc.from_pure_state(black_box(&state)).unwrap())
        })
    });
    
    c.bench_function("purity_calculation", |b| {
        b.iter(|| {
            black_box(density_calc.purity(black_box(&density)).unwrap())
        })
    });
    
    c.bench_function("entropy_calculation", |b| {
        b.iter(|| {
            black_box(density_calc.entropy(black_box(&density)).unwrap())
        })
    });
    
    c.bench_function("coherence_calculation", |b| {
        b.iter(|| {
            black_box(density_calc.coherence(black_box(&density)).unwrap())
        })
    });
    
    c.bench_function("density_matrix_validation", |b| {
        b.iter(|| {
            black_box(density_calc.is_valid(black_box(&density)).unwrap())
        })
    });
}

fn bench_expectation_values(c: &mut Criterion) {
    let detector = QuantumRegimeDetector::new().unwrap();
    let state = create_test_state(100).unwrap();
    
    let position_op = PositionOperator::new();
    let momentum_op = MomentumOperator::new(1.0);
    
    c.bench_function("position_expectation", |b| {
        b.iter(|| {
            black_box(detector.expectation_value(black_box(&state), black_box(&position_op)).unwrap())
        })
    });
    
    c.bench_function("momentum_expectation", |b| {
        b.iter(|| {
            black_box(detector.expectation_value(black_box(&state), black_box(&momentum_op)).unwrap())
        })
    });
    
    c.bench_function("position_variance", |b| {
        b.iter(|| {
            black_box(detector.variance(black_box(&state), black_box(&position_op)).unwrap())
        })
    });
    
    c.bench_function("momentum_variance", |b| {
        b.iter(|| {
            black_box(detector.variance(black_box(&state), black_box(&momentum_op)).unwrap())
        })
    });
}

fn bench_signal_generation(c: &mut Criterion) {
    let state = create_test_state(100).unwrap();
    
    let signal_types = vec![
        SignalType::Momentum,
        SignalType::MeanReversion,
        SignalType::Liquidity,
        SignalType::Volatility,
    ];
    
    for signal_type in signal_types {
        let signal_gen = QuantumSignalGenerator::new(signal_type.clone());
        
        c.bench_function(&format!("signal_generation_{:?}", signal_type), |b| {
            b.iter(|| {
                black_box(signal_gen.generate_from_state(black_box(&state)).unwrap())
            })
        });
    }
}

fn bench_event_horizon(c: &mut Criterion) {
    let mut horizon_tracker = EventHorizonTracker::new(HorizonConfig::default());
    
    c.bench_function("event_horizon_update", |b| {
        b.iter(|| {
            black_box(horizon_tracker.update_event(black_box(EventType::Trade)).unwrap())
        })
    });
    
    c.bench_function("event_velocity_calculation", |b| {
        b.iter(|| {
            black_box(horizon_tracker.event_velocity(black_box(0.1)).unwrap())
        })
    });
    
    c.bench_function("horizon_normalization", |b| {
        b.iter(|| {
            black_box(horizon_tracker.normalize_to_horizon(black_box(100.0)).unwrap())
        })
    });
}

fn bench_market_hamiltonian(c: &mut Criterion) {
    let hamiltonian_builder = MarketHamiltonianImpl::new();
    
    let prices: Vec<f64> = (0..100).map(|i| 100.0 + i as f64 * 0.25).collect();
    let volumes: Vec<f64> = (0..100).map(|i| 100.0 + (i as f64 * 5.0) % 200.0).collect();
    
    let market_state = MarketState {
        prices: prices.clone(),
        gofi: 0.1,
        effective_mass: 1000.0,
        volumes: volumes.clone(),
        horizon: EventHorizonState {
            event_count: 100,
            event_weights: dashmap::DashMap::new(),
            normalization_factor: 1.0,
            last_update: chrono::Utc::now(),
        },
    };
    
    c.bench_function("hamiltonian_construction", |b| {
        b.iter(|| {
            black_box(hamiltonian_builder.build_hamiltonian(black_box(&market_state)).unwrap())
        })
    });
    
    c.bench_function("kinetic_term_calculation", |b| {
        b.iter(|| {
            black_box(hamiltonian_builder.kinetic_term(black_box(0.1), black_box(1000.0)).unwrap())
        })
    });
    
    c.bench_function("potential_term_calculation", |b| {
        b.iter(|| {
            black_box(hamiltonian_builder.potential_term(black_box(&volumes)).unwrap())
        })
    });
    
    c.bench_function("coupling_strength_calculation", |b| {
        b.iter(|| {
            black_box(hamiltonian_builder.coupling_strength(black_box(0.1), black_box(1000.0)).unwrap())
        })
    });
}

fn bench_mixed_state_operations(c: &mut Criterion) {
    let density_calc = DensityMatrix::new();
    
    // Create mixed state
    let prices = vec![100.0, 101.0, 102.0];
    
    let amplitudes1 = vec![
        Complex64::new(1.0, 0.0),
        Complex64::new(0.0, 0.0),
        Complex64::new(0.0, 0.0),
    ];
    let state1 = QuantumState::new(prices.clone(), amplitudes1).unwrap();
    
    let amplitudes2 = vec![
        Complex64::new(0.0, 0.0),
        Complex64::new(1.0, 0.0),
        Complex64::new(0.0, 0.0),
    ];
    let state2 = QuantumState::new(prices, amplitudes2).unwrap();
    
    let states = vec![&state1, &state2];
    let probabilities = vec![0.7, 0.3];
    
    c.bench_function("mixed_state_creation", |b| {
        b.iter(|| {
            black_box(density_calc.from_mixed_state(black_box(&states), black_box(&probabilities)).unwrap())
        })
    });
    
    let density = density_calc.from_mixed_state(&states, &probabilities).unwrap();
    
    c.bench_function("mixed_state_purity", |b| {
        b.iter(|| {
            black_box(density_calc.purity(black_box(&density)).unwrap())
        })
    });
    
    c.bench_function("decoherence_operation", |b| {
        b.iter(|| {
            black_box(density_calc.decohere(black_box(&density), black_box(0.1)).unwrap())
        })
    });
}

fn bench_throughput(c: &mut Criterion) {
    let detector = QuantumRegimeDetector::new().unwrap();
    let signal_gen = QuantumSignalGenerator::new(SignalType::Momentum);
    
    // Create multiple states for throughput testing
    let states: Vec<QuantumState> = (0..1000)
        .map(|_| create_test_state(100).unwrap())
        .collect();
    
    c.bench_function("regime_detection_throughput", |b| {
        b.iter(|| {
            for state in &states {
                black_box(detector.analyze_state(black_box(state)).unwrap());
            }
        })
    });
    
    c.bench_function("signal_generation_throughput", |b| {
        b.iter(|| {
            for state in &states {
                black_box(signal_gen.generate_from_state(black_box(state)).unwrap());
            }
        })
    });
}

fn bench_memory_usage(c: &mut Criterion) {
    // Test memory allocation patterns
    c.bench_function("state_creation_memory", |b| {
        b.iter(|| {
            let state = create_test_state(1000).unwrap();
            black_box(state);
        })
    });
    
    c.bench_function("density_matrix_memory", |b| {
        b.iter(|| {
            let state = create_test_state(1000).unwrap();
            let density_calc = DensityMatrix::new();
            let density = density_calc.from_pure_state(&state).unwrap();
            black_box(density);
        })
    });
}

fn bench_numerical_stability(c: &mut Criterion) {
    let density_calc = DensityMatrix::with_tolerance(1e-15);
    
    // Test with edge cases
    c.bench_function("small_amplitudes", |b| {
        b.iter(|| {
            let prices = vec![100.0, 101.0, 102.0];
            let amplitudes = vec![
                Complex64::new(1e-10, 0.0),
                Complex64::new(1e-10, 0.0),
                Complex64::new(1e-10, 0.0),
            ];
            let state = QuantumState::new(prices, amplitudes).unwrap();
            let density = density_calc.from_pure_state(&state).unwrap();
            black_box(density_calc.is_valid(&density).unwrap());
        })
    });
    
    c.bench_function("large_amplitudes", |b| {
        b.iter(|| {
            let prices = vec![100.0, 101.0, 102.0];
            let amplitudes = vec![
                Complex64::new(1e10, 0.0),
                Complex64::new(1e10, 0.0),
                Complex64::new(1e10, 0.0),
            ];
            let state = QuantumState::new(prices, amplitudes).unwrap();
            let density = density_calc.from_pure_state(&state).unwrap();
            black_box(density_calc.is_valid(&density).unwrap());
        })
    });
}

criterion_group!(
    benches,
    bench_regime_detection,
    bench_density_matrix_operations,
    bench_expectation_values,
    bench_signal_generation,
    bench_event_horizon,
    bench_market_hamiltonian,
    bench_mixed_state_operations,
    bench_throughput,
    bench_memory_usage,
    bench_numerical_stability
);

criterion_main!(benches);
