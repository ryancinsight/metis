//! Demonstration infusion arithmetic with explicit numerical and configured rate bounds.
//!
//! Bounds are example engineering inputs, not validated clinical guidance or
//! evidence of regulatory compliance. Arithmetic uses the wire contract's binary64.
//! Each input is an aequitas quantity, so a mass, a concentration and a dose
//! rate cannot be passed in one another's place. The rate identity is evaluated
//! in the canonical clinical units; its scale factors are the aequitas hour,
//! minute and kilo-prefix definitions.

use metis_core::error::{ErrorCode, MetisError, Result};
use metis_core::units::{
    DrugConcentration, MicrogramsPerKilogramMinute, MilligramsPerHour, MillilitersPerHour,
    PatientMass, drug_concentration_mg_per_ml, drug_milligrams_per_hour,
    infusion_milliliters_per_hour, kilograms, milligrams_per_millilitre, patient_mass_kg,
};

/// Bounded patient weight (valid range: 0.25 kg to 500.0 kg).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PatientWeightKg(PatientMass);

impl PatientWeightKg {
    /// Minimum weight admitted by this demonstration.
    pub const MIN_WEIGHT_KG: f64 = 0.25;
    /// Maximum weight admitted by this demonstration.
    pub const MAX_WEIGHT_KG: f64 = 500.0;

    /// Creates a validated weight or returns `MetisError`.
    ///
    /// # Errors
    /// Rejects nonfinite values and values outside the documented interval.
    pub fn new(weight: PatientMass) -> Result<Self> {
        let kilograms = kilograms(weight);
        if kilograms.is_nan() || kilograms.is_infinite() {
            return Err(MetisError::clinical(
                ErrorCode::NumericInstability,
                "Patient weight cannot be NaN or Infinite",
            ));
        }
        if !(Self::MIN_WEIGHT_KG..=Self::MAX_WEIGHT_KG).contains(&kilograms) {
            return Err(MetisError::clinical(
                ErrorCode::InvalidPatientWeight,
                format!(
                    "Weight {kilograms} kg outside demonstration bounds [{}, {}]",
                    Self::MIN_WEIGHT_KG,
                    Self::MAX_WEIGHT_KG
                ),
            ));
        }
        Ok(Self(patient_mass_kg(kilograms)))
    }

    /// Returns the patient mass.
    #[must_use]
    pub const fn mass(self) -> PatientMass {
        self.0
    }

    /// Returns the weight in kilograms.
    #[must_use]
    pub fn kilograms(self) -> f64 {
        kilograms(self.0)
    }
}

/// Drug concentration (valid range: 0.001 to 1000.0 mg/mL).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DrugConcentrationMgMl(DrugConcentration);

impl DrugConcentrationMgMl {
    /// Minimum concentration admitted by this demonstration.
    pub const MIN_CONC: f64 = 0.001;
    /// Maximum concentration admitted by this demonstration.
    pub const MAX_CONC: f64 = 1000.0;

    /// Creates a validated concentration or returns `MetisError`.
    ///
    /// # Errors
    /// Rejects nonfinite values and values outside the documented interval.
    pub fn new(concentration: DrugConcentration) -> Result<Self> {
        let milligrams_per_millilitre = milligrams_per_millilitre(concentration);
        if milligrams_per_millilitre.is_nan() || milligrams_per_millilitre.is_infinite() {
            return Err(MetisError::clinical(
                ErrorCode::NumericInstability,
                "Drug concentration cannot be NaN or Infinite",
            ));
        }
        if !(Self::MIN_CONC..=Self::MAX_CONC).contains(&milligrams_per_millilitre) {
            return Err(MetisError::clinical(
                ErrorCode::InvalidDrugConcentration,
                format!(
                    "Concentration {milligrams_per_millilitre} mg/mL outside demonstration bounds [{}, {}]",
                    Self::MIN_CONC,
                    Self::MAX_CONC
                ),
            ));
        }
        Ok(Self(drug_concentration_mg_per_ml(
            milligrams_per_millilitre,
        )))
    }

    /// Returns the concentration.
    #[must_use]
    pub const fn concentration(self) -> DrugConcentration {
        self.0
    }

    /// Returns the concentration in milligrams per millilitre.
    #[must_use]
    pub fn milligrams_per_millilitre(self) -> f64 {
        milligrams_per_millilitre(self.0)
    }
}

/// Target dosage rate in micrograms per kilogram per minute.
///
/// The canonical bits are stored directly. [`MicrogramsPerKilogramMinute::quantity`]
/// projects them into the aequitas dose-rate quantity; that projection is not a
/// bit-identity for every finite input, so the frame keeps this newtype.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TargetDoseRate(MicrogramsPerKilogramMinute);

impl TargetDoseRate {
    /// Minimum dose admitted by this demonstration.
    pub const MIN_DOSE: f64 = 0.0001;
    /// Maximum dose admitted by this demonstration.
    pub const MAX_DOSE: f64 = 100.0;

    /// Creates a validated dose rate or returns `MetisError`.
    ///
    /// # Errors
    /// Rejects nonfinite values and values outside the documented interval.
    pub fn new(dose: MicrogramsPerKilogramMinute) -> Result<Self> {
        let micrograms = dose.value();
        if micrograms.is_nan() || micrograms.is_infinite() {
            return Err(MetisError::clinical(
                ErrorCode::NumericInstability,
                "Target dose cannot be NaN or Infinite",
            ));
        }
        if !(Self::MIN_DOSE..=Self::MAX_DOSE).contains(&micrograms) {
            return Err(MetisError::clinical(
                ErrorCode::InvalidTargetDose,
                format!(
                    "Dose {micrograms} mcg/kg/min outside demonstration bounds [{}, {}]",
                    Self::MIN_DOSE,
                    Self::MAX_DOSE
                ),
            ));
        }
        Ok(Self(dose))
    }

    /// Returns the canonical dose rate.
    #[must_use]
    pub const fn dose(self) -> MicrogramsPerKilogramMinute {
        self.0
    }

    /// Returns the dose in micrograms per kilogram per minute.
    #[must_use]
    pub const fn micrograms_per_kilogram_minute(self) -> f64 {
        self.0.value()
    }
}

/// Adult volumetric ceiling. Distinct from [`PediatricInfusionCeiling`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AdultInfusionCeiling(MillilitersPerHour);

impl AdultInfusionCeiling {
    /// Ceiling from millilitres per hour. Finiteness is checked by [`SafetyEnvelope::new`].
    #[must_use]
    pub const fn milliliters_per_hour(milliliters_per_hour: f64) -> Self {
        Self(MillilitersPerHour::new(milliliters_per_hour))
    }

    /// Millilitres per hour.
    #[must_use]
    pub const fn value(self) -> f64 {
        self.0.value()
    }
}

/// Pediatric volumetric ceiling. Distinct from [`AdultInfusionCeiling`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PediatricInfusionCeiling(MillilitersPerHour);

impl PediatricInfusionCeiling {
    /// Ceiling from millilitres per hour. Finiteness is checked by [`SafetyEnvelope::new`].
    #[must_use]
    pub const fn milliliters_per_hour(milliliters_per_hour: f64) -> Self {
        Self(MillilitersPerHour::new(milliliters_per_hour))
    }

    /// Millilitres per hour.
    #[must_use]
    pub const fn value(self) -> f64 {
        self.0.value()
    }
}

/// Clinical safety envelope parameters.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SafetyEnvelope {
    /// Maximum allowable infusion rate for adults.
    max_adult_rate: AdultInfusionCeiling,
    /// Maximum allowable infusion rate for pediatric patients.
    max_pediatric_rate: PediatricInfusionCeiling,
    /// Patient mass below which pediatric rules apply.
    pediatric_weight_threshold: PatientMass,
}

impl SafetyEnvelope {
    /// Validates demonstration limits and a weight threshold.
    ///
    /// # Errors
    /// Rejects nonfinite or nonpositive ceilings, a pediatric ceiling above the
    /// adult ceiling, and thresholds outside the supported weight interval.
    ///
    /// # Examples
    /// ```
    /// use metis_backend::clinical::{AdultInfusionCeiling, PediatricInfusionCeiling, SafetyEnvelope};
    /// use metis_core::units::patient_mass_kg;
    /// let envelope = SafetyEnvelope::new(
    ///     AdultInfusionCeiling::milliliters_per_hour(300.0),
    ///     PediatricInfusionCeiling::milliliters_per_hour(50.0),
    ///     patient_mass_kg(35.0),
    /// )?;
    /// # Ok::<(), metis_core::error::MetisError>(())
    /// ```
    pub fn new(
        adult: AdultInfusionCeiling,
        pediatric: PediatricInfusionCeiling,
        threshold: PatientMass,
    ) -> Result<Self> {
        let adult_ml_hr = adult.value();
        let pediatric_ml_hr = pediatric.value();
        let threshold_kg = kilograms(threshold);
        if !adult_ml_hr.is_finite()
            || !pediatric_ml_hr.is_finite()
            || !threshold_kg.is_finite()
            || adult_ml_hr <= 0.0
            || pediatric_ml_hr <= 0.0
            || pediatric_ml_hr > adult_ml_hr
            || !(PatientWeightKg::MIN_WEIGHT_KG..=PatientWeightKg::MAX_WEIGHT_KG)
                .contains(&threshold_kg)
        {
            return Err(MetisError::clinical(
                ErrorCode::ClinicalInterlockBlocked,
                "Envelope requires finite positive ordered ceilings and a supported weight threshold",
            ));
        }
        Ok(Self {
            max_adult_rate: AdultInfusionCeiling::milliliters_per_hour(adult_ml_hr),
            max_pediatric_rate: PediatricInfusionCeiling::milliliters_per_hour(pediatric_ml_hr),
            pediatric_weight_threshold: patient_mass_kg(threshold_kg),
        })
    }
}

impl Default for SafetyEnvelope {
    fn default() -> Self {
        Self {
            max_adult_rate: AdultInfusionCeiling::milliliters_per_hour(300.0),
            max_pediatric_rate: PediatricInfusionCeiling::milliliters_per_hour(50.0),
            pediatric_weight_threshold: patient_mass_kg(35.0),
        }
    }
}

/// Calculated infusion rate with clinical approval status.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ClinicalCalculationResult {
    /// Calculated infusion rate in millilitres per hour.
    infusion_rate: MillilitersPerHour,
    /// Total drug delivery rate in milligrams per hour.
    drug_rate: MilligramsPerHour,
    /// Whether pediatric safety limits were enforced.
    is_pediatric: bool,
}

impl ClinicalCalculationResult {
    /// Infusion rate in millilitres per hour.
    #[must_use]
    pub const fn infusion_rate(self) -> MillilitersPerHour {
        self.infusion_rate
    }

    /// Drug delivery rate in milligrams per hour.
    #[must_use]
    pub const fn drug_rate(self) -> MilligramsPerHour {
        self.drug_rate
    }

    /// Infusion rate in millilitres per hour.
    #[must_use]
    pub const fn rate_ml_hr(self) -> f64 {
        self.infusion_rate.value()
    }

    /// Drug delivery rate in milligrams per hour.
    #[must_use]
    pub const fn drug_rate_mg_hr(self) -> f64 {
        self.drug_rate.value()
    }

    /// Whether the pediatric ceiling applied.
    #[must_use]
    pub const fn is_pediatric(self) -> bool {
        self.is_pediatric
    }
}

/// Evaluates a controlled infusion rate calculation under a strict safety envelope.
///
/// The canonical identity is
/// `mL/h = (mcg/kg/min · kg · minutes_per_hour) / (mg/mL · micrograms_per_milligram)`.
/// `minutes_per_hour` is the aequitas hour-to-minute scale quotient and
/// `micrograms_per_milligram` is the kilo prefix factor. Both are the integers
/// the historical expression used, so the binary64 result is unchanged.
/// The boundary is inclusive: a rate equal to its ceiling succeeds. The pediatric
/// limit applies strictly below the configured weight threshold.
///
/// # Errors
/// Rejects nonfinite output and rates above the applicable ceiling.
///
/// # Examples
/// ```compile_fail,E0308
/// use metis_backend::clinical::{DrugConcentrationMgMl, PatientWeightKg};
/// use metis_core::units::drug_concentration_mg_per_ml;
/// let _ = PatientWeightKg::new(drug_concentration_mg_per_ml(4.0));
/// ```
pub fn calculate_infusion_rate(
    weight: PatientWeightKg,
    concentration: DrugConcentrationMgMl,
    dose: TargetDoseRate,
    envelope: &SafetyEnvelope,
) -> Result<ClinicalCalculationResult> {
    let rate_ml_hr =
        infusion_milliliters_per_hour(weight.mass(), concentration.concentration(), dose.dose());

    if rate_ml_hr.is_nan() || rate_ml_hr.is_infinite() {
        return Err(MetisError::clinical(
            ErrorCode::NumericInstability,
            "Calculation produced non-finite infusion rate",
        ));
    }

    let is_pediatric = weight.kilograms() < kilograms(envelope.pediatric_weight_threshold);
    let max_allowed = if is_pediatric {
        envelope.max_pediatric_rate.value()
    } else {
        envelope.max_adult_rate.value()
    };

    if rate_ml_hr > max_allowed {
        let err_code = if is_pediatric {
            ErrorCode::PediatricRateExceeded
        } else {
            ErrorCode::RateExceedsSafetyEnvelope
        };
        return Err(MetisError::clinical(
            err_code,
            format!(
                "Calculated rate {rate_ml_hr:.3} mL/hr exceeds configured demonstration limit {max_allowed:.3} mL/hr"
            ),
        ));
    }

    let drug_rate_mg_hr = drug_milligrams_per_hour(rate_ml_hr, concentration.concentration());

    Ok(ClinicalCalculationResult {
        infusion_rate: MillilitersPerHour::new(rate_ml_hr),
        drug_rate: MilligramsPerHour::new(drug_rate_mg_hr),
        is_pediatric,
    })
}
