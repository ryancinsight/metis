//! Canonical clinical units.
//!
//! The binary frame stores one binary64 per field and no extra tag. The unit
//! is the field's type. Kilograms and milligrams per millilitre are stored as
//! aequitas quantities because those unit scales are exactly one, so
//! `in_unit(from_unit(x))` preserves every bit. Dose rate, infusion rate and
//! drug-mass rate have scales that are not one: projecting an arbitrary
//! binary64 into the quantity and back is not the identity. Those three stay
//! in transparent canonical newtypes, and [`DosePerBodyMass`], [`InfusionRate`]
//! and [`DrugMassRate`] are available as projections. The frame always writes
//! the canonical bits.
//!
//! The rate identity uses the aequitas hour/minute scale quotient and the kilo
//! prefix factor. Both are the integers 60 and 1000, which is the historical
//! binary64 expression.

use std::fmt;

use aequitas::quantity::Quantity;
use aequitas::systems::si::dimensions::Time as TimeDimension;
use aequitas::systems::si::quantities::{
    BodyMassSpecificDoseRate, Mass, MassConcentration, MassFlowRate, VolumetricFlowRate,
};
use aequitas::systems::si::units::{
    Gram, Hour, Kilogram, Liter, MicrogramPerKilogramMinute, Minute,
};
use aequitas::unit::prefixes::{Kilo, Milli, Prefix};
use aequitas::unit::{Prefixed, Quotient, Unit, UnitDimension};

/// Milligram, `10⁻³ g`.
pub type Milligram = Prefixed<Milli, Gram>;
/// Millilitre, `10⁻³ L`.
pub type Milliliter = Prefixed<Milli, Liter>;
/// Milligrams per millilitre. The coherent scale is exactly one.
pub type MilligramPerMilliliter = Quotient<Milligram, Milliliter>;
/// Millilitres per hour.
pub type MilliliterPerHourUnit = Quotient<Milliliter, Hour>;
/// Milligrams per hour. The quotient's dimension is untagged mass per time.
pub type MilligramPerHourUnit = Quotient<Milligram, Hour>;

/// Patient mass. The coherent value is the kilogram value.
pub type PatientMass = Mass<f64>;
/// Drug mass per mixture volume.
pub type DrugConcentration = MassConcentration<f64>;
/// Drug mass per patient mass per time.
pub type DosePerBodyMass = BodyMassSpecificDoseRate<f64>;
/// Infusion volume per time.
pub type InfusionRate = VolumetricFlowRate<f64>;
/// Drug mass per time.
pub type DrugMassRate = MassFlowRate<f64>;

/// Micrograms per kilogram per minute, with the caller's bits preserved.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MicrogramsPerKilogramMinute(f64);

impl MicrogramsPerKilogramMinute {
    /// Canonical dose-rate value.
    #[must_use]
    pub const fn new(micrograms_per_kilogram_minute: f64) -> Self {
        Self(micrograms_per_kilogram_minute)
    }

    /// The canonical value.
    #[must_use]
    pub const fn value(self) -> f64 {
        self.0
    }

    /// Projection into the body-mass dose-rate quantity.
    #[must_use]
    pub fn quantity(self) -> DosePerBodyMass {
        DosePerBodyMass::from_unit::<MicrogramPerKilogramMinute>(self.0)
    }
}

impl fmt::Display for MicrogramsPerKilogramMinute {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(formatter)
    }
}

/// Millilitres per hour, with the calculated bits preserved.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MillilitersPerHour(f64);

impl MillilitersPerHour {
    /// Canonical infusion-rate value.
    #[must_use]
    pub const fn new(milliliters_per_hour: f64) -> Self {
        Self(milliliters_per_hour)
    }

    /// The canonical value.
    #[must_use]
    pub const fn value(self) -> f64 {
        self.0
    }

    /// Projection into the volumetric-flow quantity.
    #[must_use]
    pub fn quantity(self) -> InfusionRate {
        InfusionRate::from_unit::<MilliliterPerHourUnit>(self.0)
    }
}

impl fmt::Display for MillilitersPerHour {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(formatter)
    }
}

/// Milligrams per hour, with the calculated bits preserved.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MilligramsPerHour(f64);

impl MilligramsPerHour {
    /// Canonical drug-rate value.
    #[must_use]
    pub const fn new(milligrams_per_hour: f64) -> Self {
        Self(milligrams_per_hour)
    }

    /// The canonical value.
    #[must_use]
    pub const fn value(self) -> f64 {
        self.0
    }

    /// Projection into the mass-flow quantity.
    ///
    /// The composed milligram-per-hour unit is untagged mass per time, while
    /// [`DrugMassRate`] carries mass-flow semantics. The base value is shared.
    #[must_use]
    pub fn quantity(self) -> DrugMassRate {
        let untagged =
            Quantity::<f64, <MilligramPerHourUnit as UnitDimension>::Dimension>::from_unit::<
                MilligramPerHourUnit,
            >(self.0);
        DrugMassRate::from_base(untagged.into_base())
    }
}

impl fmt::Display for MilligramsPerHour {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(formatter)
    }
}

/// Minutes in one hour, from the aequitas hour and minute scales.
#[must_use]
pub fn minutes_per_hour() -> f64 {
    <Hour as Unit<TimeDimension>>::SCALE / <Minute as Unit<TimeDimension>>::SCALE
}

/// Micrograms in one milligram: the kilo prefix factor, the integer `1000`.
///
/// Dividing the milli and micro scale factors is one ulp above this integer
/// because each negative power of ten is rounded. The rate identity uses the
/// integer.
#[must_use]
pub fn micrograms_per_milligram() -> f64 {
    <Kilo as Prefix<Gram>>::FACTOR
}

/// Patient mass from a kilogram value. The kilogram scale is one, so the bits are kept.
#[must_use]
pub fn patient_mass_kg(kilograms: f64) -> PatientMass {
    PatientMass::from_unit::<Kilogram>(kilograms)
}

/// Kilograms in `mass`.
#[must_use]
pub fn kilograms(mass: PatientMass) -> f64 {
    mass.in_unit::<Kilogram>()
}

/// Concentration from milligrams per millilitre. The scale is one, so the bits are kept.
#[must_use]
pub fn drug_concentration_mg_per_ml(milligrams_per_millilitre: f64) -> DrugConcentration {
    DrugConcentration::from_unit::<MilligramPerMilliliter>(milligrams_per_millilitre)
}

/// Milligrams per millilitre in `concentration`.
#[must_use]
pub fn milligrams_per_millilitre(concentration: DrugConcentration) -> f64 {
    concentration.in_unit::<MilligramPerMilliliter>()
}

/// Infusion rate in the canonical clinical units.
#[must_use]
pub fn infusion_milliliters_per_hour(
    mass: PatientMass,
    concentration: DrugConcentration,
    dose: MicrogramsPerKilogramMinute,
) -> f64 {
    (dose.value() * kilograms(mass) * minutes_per_hour())
        / (milligrams_per_millilitre(concentration) * micrograms_per_milligram())
}

/// Drug delivery for an infusion at `concentration`.
///
/// One millilitre per hour of a one-milligram-per-millilitre solution is one
/// milligram per hour.
#[must_use]
pub fn drug_milligrams_per_hour(
    infusion_ml_per_hour: f64,
    concentration: DrugConcentration,
) -> f64 {
    infusion_ml_per_hour * milligrams_per_millilitre(concentration)
}

/// Absolute distance between two binary64 values, in units of the last place of `expected`.
#[must_use]
pub fn ulp_distance(actual: f64, expected: f64) -> u64 {
    if actual.to_bits() == expected.to_bits() {
        return 0;
    }
    actual.to_bits().abs_diff(expected.to_bits())
}

#[cfg(test)]
mod tests {
    use super::{
        DrugConcentration, MicrogramsPerKilogramMinute, MilligramsPerHour, MillilitersPerHour,
        PatientMass, drug_concentration_mg_per_ml, drug_milligrams_per_hour,
        infusion_milliliters_per_hour, kilograms, micrograms_per_milligram,
        milligrams_per_millilitre, minutes_per_hour, patient_mass_kg, ulp_distance,
    };

    #[test]
    fn scale_quotients_are_the_historical_integers() {
        assert_eq!(minutes_per_hour().to_bits(), 60.0_f64.to_bits());
        assert_eq!(micrograms_per_milligram().to_bits(), 1_000.0_f64.to_bits());
    }

    #[test]
    fn canonical_identity_matches_the_historical_product_bit_for_bit() {
        let cases = [
            (70.0, 4.0, 0.5),
            (25.0, 1.5, 0.5),
            (68.5, 2.0, 0.25),
            (60.0, 2.0, 0.2),
            (72.5, 4.0, 0.5),
            (0.25, 0.001, 0.0001),
            (500.0, 1000.0, 100.0),
            (100.0, 0.1, 10.0),
            (100.0, 1.0, 10.0),
        ];
        for (weight, concentration, dose) in cases {
            let mass = patient_mass_kg(weight);
            let mixture = drug_concentration_mg_per_ml(concentration);
            let rate = MicrogramsPerKilogramMinute::new(dose);
            assert_eq!(kilograms(mass).to_bits(), weight.to_bits());
            assert_eq!(
                milligrams_per_millilitre(mixture).to_bits(),
                concentration.to_bits()
            );
            let historical = (dose * weight * 60.0) / (concentration * 1000.0);
            let infusion = infusion_milliliters_per_hour(mass, mixture, rate);
            assert_eq!(
                infusion.to_bits(),
                historical.to_bits(),
                "{weight} {concentration} {dose}"
            );
            let drug = drug_milligrams_per_hour(infusion, mixture);
            assert_eq!(drug.to_bits(), (historical * concentration).to_bits());
            assert_eq!(
                MillilitersPerHour::new(infusion).value().to_bits(),
                infusion.to_bits()
            );
            assert_eq!(
                MilligramsPerHour::new(drug).value().to_bits(),
                drug.to_bits()
            );
            let projected_infusion = MillilitersPerHour::new(infusion).quantity();
            let projected_drug = MilligramsPerHour::new(drug).quantity();
            assert!(
                ulp_distance(
                    projected_infusion.in_unit::<super::MilliliterPerHourUnit>(),
                    infusion
                ) <= 1,
                "infusion projection"
            );
            let drug_back = {
                let untagged = aequitas::quantity::Quantity::<
                    f64,
                    <super::MilligramPerHourUnit as aequitas::unit::UnitDimension>::Dimension,
                >::from_base(projected_drug.into_base());
                untagged.in_unit::<super::MilligramPerHourUnit>()
            };
            assert!(ulp_distance(drug_back, drug) <= 1, "drug projection");
        }
    }

    #[test]
    fn canonical_newtypes_do_not_share_a_type() {
        fn assert_distinct<T, U>() {}
        assert_distinct::<MicrogramsPerKilogramMinute, MillilitersPerHour>();
        assert_distinct::<MillilitersPerHour, MilligramsPerHour>();
        assert_distinct::<PatientMass, DrugConcentration>();
    }
}
