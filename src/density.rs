//! Density matrix operations with numerical stability and Bra-Ket notation.
//! 
//! Implements ρ = |ψ⟩⟨ψ| for pure states and mixed state operations with
//! proper normalization and physical validity checks.

use crate::prelude::*;
use quantum_state::QuantumState;
use num_complex::Complex64;
use nalgebra::DMatrix;
use anyhow::{Result, anyhow};
use num_complex::ComplexFloat;

/// Density matrix implementation with numerical stability
pub struct DensityMatrixImpl {
    /// Numerical tolerance for validity checks
    tolerance: f64,
    /// Minimum eigenvalue threshold for regularization
    min_eigenvalue: f64,
}

impl DensityMatrixImpl {
    /// Create new density matrix calculator
    pub fn new() -> Self {
        Self {
            tolerance: 1e-12,
            min_eigenvalue: 1e-15,
        }
    }
    
    /// Create with custom tolerance
    pub fn with_tolerance(tolerance: f64) -> Self {
        Self {
            tolerance,
            min_eigenvalue: tolerance / 100.0,
        }
    }
    
    /// Create density matrix from pure state: ρ = |ψ⟩⟨ψ|
    /// 
    /// # Mathematical Foundation
    /// 
    /// For a pure state |ψ⟩ = Σᵢ ψᵢ|i⟩, the density matrix is:
    /// 
    /// ρ = |ψ⟩⟨ψ| = Σᵢⱼ ψᵢ ψⱼ* |i⟩⟨j|
    /// 
    /// where ρᵢⱼ = ψᵢ ψⱼ*
    pub fn from_pure_state(&self, state: &QuantumState) -> Result<DensityMatrixData> {
        let amplitudes = state.amplitudes();
        let n = amplitudes.len();
        
        if n == 0 {
            return Err(anyhow!("Cannot create density matrix from empty state"));
        }
        
        // Create matrix elements: ρ_ij = ψ_i * ψ_j*
        let mut elements = DMatrix::<Complex64>::zeros(n, n);
        
        for i in 0..n {
            for j in 0..n {
                elements[(i, j)] = amplitudes[i] * amplitudes[j].conj();
            }
        }
        
        let density = DensityMatrixData {
            elements,
            dimension: n,
            tolerance: self.tolerance,
        };
        
        // Validate physical properties
        self.validate_density_matrix(&density)?;
        
        Ok(density)
    }
    
    /// Create density matrix from mixed state: ρ = Σᵢ pᵢ|ψᵢ⟩⟨ψᵢ|
    /// 
    /// # Arguments
    /// 
    /// * `states` - Vector of quantum states |ψᵢ⟩
    /// * `probabilities` - Corresponding probabilities pᵢ (must sum to 1)
    pub fn from_mixed_state(
        &self, 
        states: &[&QuantumState], 
        probabilities: &[f64]
    ) -> Result<DensityMatrixData> {
        if states.is_empty() {
            return Err(anyhow!("No states provided for mixed density matrix"));
        }
        
        if states.len() != probabilities.len() {
            return Err(anyhow!("States and probabilities must have same length"));
        }
        
        // Check probability normalization
        let prob_sum: f64 = probabilities.iter().sum();
        if (prob_sum - 1.0).abs() > self.tolerance {
            return Err(anyhow!("Probabilities must sum to 1, got {}", prob_sum));
        }
        
        // Check all probabilities are non-negative
        for (i, &p) in probabilities.iter().enumerate() {
            if p < -self.tolerance {
                return Err(anyhow!("Negative probability at index {}: {}", i, p));
            }
        }
        
        let n = states[0].len();
        
        // Check all states have same dimension
        for state in states {
            if state.len() != n {
                return Err(anyhow!("All states must have same dimension"));
            }
        }
        
        // Create mixed density matrix: ρ = Σᵢ pᵢ|ψᵢ⟩⟨ψᵢ|
        let mut elements = DMatrix::<Complex64>::zeros(n, n);
        
        for (state, &prob) in states.iter().zip(probabilities.iter()) {
            let amplitudes = state.amplitudes();
            
            for i in 0..n {
                for j in 0..n {
                    elements[(i, j)] += prob * amplitudes[i] * amplitudes[j].conj();
                }
            }
        }
        
        let density = DensityMatrixData {
            elements,
            dimension: n,
            tolerance: self.tolerance,
        };
        
        self.validate_density_matrix(&density)?;
        
        Ok(density)
    }
    
    /// Calculate purity: γ = tr(ρ²)
    /// 
    /// # Physical Interpretation
    /// 
    /// - γ = 1: Pure state (completely coherent)
    /// - 0 < γ < 1: Mixed state (partial coherence)
    /// - γ = 0: Maximally mixed state (no coherence)
    pub fn purity(&self, density: &DensityMatrixData) -> Result<f64> {
        // Calculate ρ²
        let rho_squared = &density.elements * &density.elements;
        
        // Calculate trace: tr(ρ²) = Σᵢ (ρ²)ᵢᵢ
        let mut trace = Complex64::new(0.0, 0.0);
        for i in 0..density.dimension {
            trace += rho_squared[(i, i)];
        }
        
        // Purity must be real and in [0, 1]
        let purity = trace.re;
        
        if purity < -self.tolerance || purity > 1.0 + self.tolerance {
            return Err(anyhow!("Purity out of bounds: {}", purity));
        }
        
        Ok(purity.clamp(0.0, 1.0))
    }
    
    /// Calculate von Neumann entropy: S = -tr(ρ ln ρ)
    /// 
    /// # Physical Interpretation
    /// 
    /// - S = 0: Pure state (no uncertainty)
    /// - S > 0: Mixed state (quantum uncertainty)
    /// - S = ln(n): Maximally mixed state (maximum uncertainty)
    pub fn entropy(&self, density: &DensityMatrixData) -> Result<f64> {
        // Get eigenvalues (they should be real for density matrix)
        let eigenvalues = self.eigenvalues(density)?;
        
        let mut entropy = 0.0;
        
        for &lambda in &eigenvalues {
            if lambda > self.tolerance {
                // S = -Σ λ ln λ
                entropy -= lambda * lambda.ln();
            }
        }
        
        Ok(entropy)
    }
    
    /// Calculate coherence measure based on off-diagonal elements
    /// 
    /// # Coherence Definition
    /// 
    /// Coherence = Σᵢ≠ⱼ |ρᵢⱼ| / Σᵢⱼ |ρᵢⱼ|
    pub fn coherence(&self, density: &DensityMatrixData) -> Result<f64> {
        let mut off_diagonal_sum = 0.0;
        let mut total_sum = 0.0;
        
        for i in 0..density.dimension {
            for j in 0..density.dimension {
                let magnitude = density.elements[(i, j)].abs();
                total_sum += magnitude;
                
                if i != j {
                    off_diagonal_sum += magnitude;
                }
            }
        }
        
        if total_sum < self.tolerance {
            return Ok(0.0);
        }
        
        Ok(off_diagonal_sum / total_sum)
    }
    
    /// Check if density matrix is physically valid
    /// 
    /// # Validity Conditions
    /// 
    /// 1. Hermitian: ρ = ρ†
    /// 2. Positive semi-definite: all eigenvalues ≥ 0
    /// 3. Unit trace: tr(ρ) = 1
    pub fn is_valid(&self, density: &DensityMatrixData) -> Result<bool> {
        // Check Hermitian property: ρ = ρ†
        for i in 0..density.dimension {
            for j in 0..density.dimension {
                let diff = (density.elements[(i, j)] - density.elements[(j, i)].conj()).abs();
                if diff > self.tolerance {
                    return Ok(false);
                }
            }
        }
        
        // Check unit trace
        let mut trace = Complex64::new(0.0, 0.0);
        for i in 0..density.dimension {
            trace += density.elements[(i, i)];
        }
        
        if (trace.re - 1.0).abs() > self.tolerance || trace.im.abs() > self.tolerance {
            return Ok(false);
        }
        
        // Check positive semi-definite (eigenvalues ≥ 0)
        let eigenvalues = self.eigenvalues(density)?;
        for &lambda in &eigenvalues {
            if lambda < -self.tolerance {
                return Ok(false);
            }
        }
        
        Ok(true)
    }
    
    /// Apply decoherence to mixed state
    /// 
    /// # Decoherence Model
    /// 
    /// ρ → (1-γ)ρ + γ(I/n) where γ is decoherence rate
    pub fn decohere(&self, density: &DensityMatrixData, rate: f64) -> Result<DensityMatrixData> {
        if rate < 0.0 || rate > 1.0 {
            return Err(anyhow!("Decoherence rate must be in [0, 1], got {}", rate));
        }
        
        let n = density.dimension;
        
        // Create maximally mixed state: I/n
        let maximally_mixed = DMatrix::<Complex64>::identity(n, n).map(|x| x / (n as f64));
        
        // Apply decoherence: ρ' = (1-γ)ρ + γ(I/n)
        let new_elements = density.elements.map(|x| x * (1.0 - rate)) + maximally_mixed;
        
        let new_density = DensityMatrixData {
            elements: new_elements,
            dimension: n,
            tolerance: density.tolerance,
        };
        
        // Renormalize to ensure unit trace
        self.normalize_trace(&new_density)
    }
    
    /// Calculate expectation value: ⟨Ô⟩ = tr(ρÔ)
    pub fn expectation_value(
        &self, 
        density: &DensityMatrixData, 
        operator_matrix: &DMatrix<Complex64>
    ) -> Result<Complex64> {
        if operator_matrix.nrows() != density.dimension || 
           operator_matrix.ncols() != density.dimension {
            return Err(anyhow!("Operator matrix dimension mismatch"));
        }
        
        // Calculate ρÔ
        let product = &density.elements * operator_matrix;
        
        // Calculate trace: tr(ρÔ)
        let mut trace = Complex64::new(0.0, 0.0);
        for i in 0..density.dimension {
            trace += product[(i, i)];
        }
        
        Ok(trace)
    }
    
    // Helper methods
    
    fn validate_density_matrix(&self, density: &DensityMatrixData) -> Result<()> {
        if !self.is_valid(density)? {
            return Err(anyhow!("Density matrix is not physically valid"));
        }
        Ok(())
    }
    
    fn eigenvalues(&self, density: &DensityMatrixData) -> Result<Vec<f64>> {
        // Convert to real symmetric matrix for eigenvalue computation
        let n = density.dimension;
        let mut real_matrix = DMatrix::<f64>::zeros(n, n);
        
        for i in 0..n {
            for j in 0..n {
                real_matrix[(i, j)] = density.elements[(i, j)].re;
            }
        }
        
        // Use nalgebra's symmetric eigenvalue decomposition
        let eigenvalues = real_matrix.symmetric_eigenvalues();
        let eigenvalue_vec = eigenvalues.data.as_vec().to_vec();
        
        // Ensure non-negative eigenvalues (numerical stability)
        let mut regularized = eigenvalue_vec;
        for eigenvalue in &mut regularized {
            if *eigenvalue < self.min_eigenvalue {
                *eigenvalue = self.min_eigenvalue;
            }
        }
        Ok(regularized)
    }
    
    fn normalize_trace(&self, density: &DensityMatrixData) -> Result<DensityMatrixData> {
        // Calculate current trace
        let mut trace = Complex64::new(0.0, 0.0);
        for i in 0..density.dimension {
            trace += density.elements[(i, i)];
        }
        
        if trace.norm() < self.tolerance {
            return Err(anyhow!("Zero trace in density matrix"));
        }
        
        // Normalize: ρ' = ρ / tr(ρ)
        let normalized_elements = density.elements.map(|x| x / trace.re);
        
        Ok(DensityMatrixData {
            elements: normalized_elements,
            dimension: density.dimension,
            tolerance: density.tolerance,
        })
    }
}

impl Default for DensityMatrixImpl {
    fn default() -> Self {
        Self::new()
    }
}

impl crate::traits::DensityMatrix for DensityMatrixImpl {
    fn from_state(&self, state: &QuantumState) -> Result<DensityMatrixData> {
        self.from_pure_state(state)
    }
    
    fn purity(&self, density: &DensityMatrixData) -> Result<f64> {
        self.purity(density)
    }
    
    fn entropy(&self, density: &DensityMatrixData) -> Result<f64> {
        self.entropy(density)
    }
    
    fn is_valid(&self, density: &DensityMatrixData) -> Result<bool> {
        self.is_valid(density)
    }
    
    fn decohere(&self, density: &DensityMatrixData, rate: f64) -> Result<DensityMatrixData> {
        self.decohere(density, rate)
    }
    
    fn coherence(&self, density: &DensityMatrixData) -> Result<f64> {
        self.coherence(density)
    }
    
    fn expectation_value(&self, density: &DensityMatrixData, operator_matrix: &nalgebra::DMatrix<Complex64>) -> Result<Complex64> {
        self.expectation_value(density, operator_matrix)
    }
}
