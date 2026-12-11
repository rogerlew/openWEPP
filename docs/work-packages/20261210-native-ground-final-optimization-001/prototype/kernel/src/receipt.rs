//! One typed receipt registry for physics, closure, and dense admission.
macro_rules! receipts {
    ($($variant:ident => $name:literal),* $(,)?) => {
        #[derive(Clone,Copy,Debug,Eq,PartialEq)]
        #[repr(usize)]
        pub enum Receipt{$($variant),*}
        pub const ALL_RECEIPTS:[Receipt;22]=[$(Receipt::$variant),*];
        pub const NAMES:[&str;22]=[$($name),*];
        impl Receipt{
            pub const fn index(self)->usize{self as usize}
            pub fn from_name(name:&str)->Option<Self>{
                match name{$($name=>Some(Self::$variant),)* _=>None}
            }
        }
    };
}
receipts! {
    InternalConduction0=>"internal_conduction.0",
    InternalConduction1=>"internal_conduction.1",
    InternalDebit0=>"internal_owner_debits.0",
    InternalDebit1=>"internal_owner_debits.1",
    InternalCredit0=>"internal_receiver_credits.0",
    InternalCredit1=>"internal_receiver_credits.1",
    IceEnergyIn=>"ledger.ice_energy_in",
    IceEnergyOut=>"ledger.ice_energy_out",
    IceIn=>"ledger.ice_in",
    IceOut=>"ledger.ice_out",
    LiquidEnergyIn=>"ledger.liquid_energy_in",
    LiquidEnergyOut=>"ledger.liquid_energy_out",
    LiquidIn=>"ledger.liquid_in",
    LiquidOut=>"ledger.liquid_out",
    VaporEnergyIn=>"ledger.vapor_energy_in",
    VaporEnergyOut=>"ledger.vapor_energy_out",
    Longwave=>"q_lw",
    Shortwave=>"q_sw",
    Sensible=>"sensible",
    TopConduction=>"top_conduction",
    TopLitterDebit=>"top_litter_debit",
    TopSoilCredit=>"top_soil_credit",
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn complete_unique_registry_roundtrips() {
        let mut names = std::collections::BTreeSet::new();
        for (i, r) in ALL_RECEIPTS.into_iter().enumerate() {
            assert_eq!(r.index(), i);
            assert!(names.insert(NAMES[i]));
            assert_eq!(Receipt::from_name(NAMES[i]), Some(r));
        }
        assert_eq!(names.len(), 22);
        assert_eq!(Receipt::from_name("unknown"), None);
    }
}
