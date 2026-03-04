//! Event-horizon based time tracking for session invariance.
//! 
//! Replaces wall-clock time with event-based counting e_H to achieve
//! session-independent performance across different market regimes.

use crate::prelude::*;
use crate::regime::{HorizonConfig, NormalizationMethod};
use anyhow::Result;
use chrono::{DateTime, Utc, Timelike};
use dashmap::DashMap;
use std::sync::atomic::{AtomicU64, Ordering};

/// Event horizon tracker for session-invariant time measurement
pub struct EventHorizonTracker {
    /// Current event count e_H
    event_count: AtomicU64,
    /// Event type weights and frequencies
    event_weights: DashMap<EventType, f64>,
    /// Configuration
    config: HorizonConfig,
    /// Session statistics
    session_stats: SessionStatistics,
    /// Last update timestamp
    last_update: AtomicU64,
}

#[derive(Debug, Clone)]
pub struct EventWeight {
    /// Weight for this event type
    weight: f64,
    /// Count of this event type
    count: u64,
    /// Average frequency per unit time
    frequency: f64,
    /// Last occurrence timestamp
    last_occurrence: DateTime<Utc>,
}

#[derive(Debug, Clone)]
pub struct SessionStatistics {
    /// Session start time
    start_time: DateTime<Utc>,
    /// Total events processed
    total_events: u64,
    /// Events per second rate
    event_rate: f64,
    /// Session type (Asian, London, NY, etc.)
    session_type: SessionType,
    /// Normalization factor for session invariance
    normalization_factor: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub enum SessionType {
    Asian,
    London,
    NewYork,
    Overlap,
    Weekend,
    Unknown,
}

impl EventHorizonTracker {
    /// Create new event horizon tracker
    pub fn new(config: HorizonConfig) -> Self {
        let event_weights = DashMap::new();
        
        // Initialize event weights
        for event_type in &config.tracked_events {
            event_weights.insert(event_type.clone(), 1.0_f64);
        }
        
        Self {
            event_count: AtomicU64::new(0),
            event_weights,
            config,
            session_stats: SessionStatistics::new(),
            last_update: AtomicU64::new(Utc::now().timestamp() as u64),
        }
    }
    
    /// Update event horizon with new event
    /// 
    /// # Event Processing
    /// 
    /// 1. Increment event count e_H
    /// 2. Update event type statistics
    /// 3. Recalculate normalization factors
    /// 4. Update session statistics
    pub fn update_event(&mut self, event_type: EventType) -> Result<EventHorizonState> {
        let now = Utc::now();
        let event_count = self.event_count.fetch_add(1, Ordering::Relaxed);
        
        // Update event type statistics
        self.update_event_statistics(&event_type, now)?;
        
        // Update session statistics
        self.update_session_statistics(now)?;
        
        // Calculate normalization factor
        let normalization_factor = self.calculate_normalization_factor()?;
        
        // Create horizon state
        let state = EventHorizonState {
            event_count,
            event_weights: self.event_weights.clone(),
            normalization_factor,
            last_update: now,
        };
        
        // Update last update timestamp
        self.last_update.store(now.timestamp() as u64, Ordering::Relaxed);
        
        Ok(state)
    }
    
    /// Calculate event-velocity: dP/de_H
    /// 
    /// # Event Velocity Definition
    /// 
    /// Event velocity measures price change per event rather than per unit time:
    /// 
    /// v_event = ΔP / Δe_H
    /// 
    /// This provides session-invariant momentum measurement
    pub fn event_velocity(&self, price_change: f64) -> Result<f64> {
        let event_count = self.event_count.load(Ordering::Relaxed);
        
        if event_count == 0 {
            return Ok(0.0);
        }
        
        // Normalize price change by event count
        let velocity = price_change / event_count as f64;
        
        // Apply session normalization
        let normalized_velocity = velocity * self.session_stats.normalization_factor;
        
        Ok(normalized_velocity)
    }
    
    /// Normalize value to event-horizon time
    /// 
    /// # Normalization Methods
    /// 
    /// - **Linear**: Direct event count
    /// - **Logarithmic**: log(1 + e_H) for compressing large counts
    /// - **Adaptive**: Session-dependent normalization
    pub fn normalize_to_horizon(&self, value: f64) -> Result<f64> {
        let event_count = self.event_count.load(Ordering::Relaxed) as f64;
        
        let normalized = match self.config.normalization_method {
            NormalizationMethod::Linear => value / (1.0 + event_count),
            NormalizationMethod::Logarithmic => value / (1.0 + event_count.ln()),
            NormalizationMethod::Adaptive => {
                value / (1.0 + event_count * self.session_stats.normalization_factor)
            }
        };
        
        Ok(normalized)
    }
    
    /// Get current horizon state
    pub fn current_horizon(&self) -> &EventHorizonState {
        // This is a simplified implementation
        // In practice, you'd need to store the current state
        unimplemented!("Current horizon state storage needed")
    }
    
    /// Get event rate (events per second)
    pub fn event_rate(&self) -> Result<f64> {
        let now = Utc::now();
        let duration = now.signed_duration_since(self.session_stats.start_time);
        let seconds = duration.num_seconds() as f64;
        
        if seconds <= 0.0 {
            return Ok(0.0);
        }
        
        let event_count = self.event_count.load(Ordering::Relaxed) as f64;
        Ok(event_count / seconds)
    }
    
    /// Detect session type based on event patterns
    pub fn detect_session_type(&self) -> SessionType {
        let event_rate = match self.event_rate() {
            Ok(rate) => rate,
            Err(_) => return SessionType::Unknown,
        };
        
        let now = Utc::now();
        let hour = now.hour() as u8;
        
        // Session detection based on time and event rate
        match hour {
            0..=6 => {
                if event_rate < 10.0 {
                    SessionType::Asian
                } else {
                    SessionType::Weekend
                }
            }
            7..=12 => {
                if event_rate > 50.0 {
                    SessionType::London
                } else {
                    SessionType::Asian
                }
            }
            13..=16 => {
                if event_rate > 100.0 {
                    SessionType::Overlap
                } else {
                    SessionType::London
                }
            }
            17..=22 => {
                if event_rate > 80.0 {
                    SessionType::NewYork
                } else {
                    SessionType::Overlap
                }
            }
            _ => SessionType::Weekend,
        }
    }
    
    /// Calculate session invariance factor
    /// 
    /// # Session Invariance
    /// 
    /// Different sessions have different event frequencies:
    /// - Asian: Low frequency, needs amplification
    /// - London: Medium frequency, baseline
    /// - New York: High frequency, needs dampening
    /// - Overlap: Very high frequency, strong dampening
    pub fn session_invariance_factor(&self, session_type: SessionType) -> f64 {
        match session_type {
            SessionType::Asian => 2.0,      // Amplify low-velocity sessions
            SessionType::London => 1.0,     // Baseline
            SessionType::NewYork => 0.5,    // Dampen high-velocity sessions
            SessionType::Overlap => 0.3,     // Strong dampening for overlaps
            SessionType::Weekend => 3.0,     // Strong amplification for weekend
            SessionType::Unknown => 1.0,     // Default
        }
    }
    
    /// Reset horizon state (useful for session changes)
    pub fn reset(&mut self) -> Result<()> {
        self.event_count.store(0, Ordering::Relaxed);
        self.last_update.store(Utc::now().timestamp() as u64, Ordering::Relaxed);
        
        // Reset event weights
        for mut weight in self.event_weights.iter_mut() {
            *weight = 1.0f64;
        }
        
        // Reset session statistics
        self.session_stats = SessionStatistics::new();
        
        Ok(())
    }
    
    // Private helper methods
    
    fn update_event_statistics(&mut self, _event_type: &EventType, _now: DateTime<Utc>) -> Result<()> {
        // Simplified implementation for now
        Ok(())
    }
    
    fn update_session_statistics(&mut self, now: DateTime<Utc>) -> Result<()> {
        let event_count = self.event_count.load(Ordering::Relaxed);
        
        // Update event rate
        let duration = now.signed_duration_since(self.session_stats.start_time);
        if duration.num_seconds() > 0 {
            self.session_stats.event_rate = event_count as f64 / duration.num_seconds() as f64;
        }
        
        self.session_stats.total_events = event_count;
        
        // Detect session type
        self.session_stats.session_type = self.detect_session_type();
        
        // Update normalization factor
        self.session_stats.normalization_factor = 
            self.session_invariance_factor(self.session_stats.session_type.clone());
        
        Ok(())
    }
    
    fn calculate_normalization_factor(&self) -> Result<f64> {
        let event_count = self.event_count.load(Ordering::Relaxed) as f64;
        
        // Base normalization on event count and session type
        let base_factor = match self.config.normalization_method {
            NormalizationMethod::Linear => 1.0 / (1.0 + event_count),
            NormalizationMethod::Logarithmic => 1.0 / (1.0 + event_count.ln()),
            NormalizationMethod::Adaptive => self.session_stats.normalization_factor,
        };
        
        Ok(base_factor)
    }
}

impl SessionStatistics {
    fn new() -> Self {
        Self {
            start_time: Utc::now(),
            total_events: 0,
            event_rate: 0.0,
            session_type: SessionType::Unknown,
            normalization_factor: 1.0,
        }
    }
}

// Default implementation is in regime.rs

impl crate::traits::EventHorizon for EventHorizonTracker {
    fn update_event(&mut self, event_type: EventType) -> Result<EventHorizonState> {
        let mut tracker = EventHorizonTracker::new(HorizonConfig::default());
        tracker.update_event(event_type)
    }
    
    fn event_velocity(&self, price_change: f64) -> Result<f64> {
        let tracker = EventHorizonTracker::new(HorizonConfig::default());
        tracker.event_velocity(price_change)
    }
    
    fn normalize_to_horizon(&self, value: f64) -> Result<f64> {
        let tracker = EventHorizonTracker::new(HorizonConfig::default());
        tracker.normalize_to_horizon(value)
    }
    
    fn current_horizon(&self) -> &EventHorizonState {
        // Return a simple placeholder state for now
        // In practice, this should return the actual current state
        static PLACEHOLDER: std::sync::OnceLock<EventHorizonState> = std::sync::OnceLock::new();
        PLACEHOLDER.get_or_init(|| EventHorizonState {
            event_count: 0,
            event_weights: DashMap::new(),
            normalization_factor: 1.0,
            last_update: Utc::now(),
        })
    }
}
