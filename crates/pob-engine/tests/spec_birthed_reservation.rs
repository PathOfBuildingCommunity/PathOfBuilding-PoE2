//! `spec/System/TestBirthedReservation_spec.lua` run against the Rust calculations (see `spec_harness`).

mod spec_harness;

spec_harness::spec_cases! { "TestBirthedReservation_spec.lua";
    absent_amulet_grants_a_reservation_free_skill: "TestBirthedReservation Absent Amulet grants a reservation-free skill",
    a_non_birthed_item_granting_the_same_skill_still_reserves_normally: "TestBirthedReservation a non-birthed item granting the same skill still reserves normally",
    a_socketed_copy_of_the_skill_still_reserves_normally: "TestBirthedReservation a socketed copy of the skill still reserves normally",
    other_birthed_amulets_also_grant_reservation_free_skills: "TestBirthedReservation other Birthed amulets also grant reservation-free skills",
    support_gems_added_to_a_birthed_granted_skill_still_reserve: "TestBirthedReservation support gems added to a birthed-granted skill still reserve",
    support_reservation_conversions_still_apply: "TestBirthedReservation support reservation conversions still apply",
}
