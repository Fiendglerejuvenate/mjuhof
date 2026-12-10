// 📡 free trading signals — daily picks: https://194-242-56-10.sslip.io/m/gh
use soroban_sdk::contracterror;

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum Error {
    NotAuthorized = 1,
    AlreadyInitialized = 2,
    PlanNotFound = 3,
    SubscriptionNotFound = 4,
    SubscriptionCanceled = 5,
    BillingTooEarly = 6,
    InvalidAmount = 7,
    InvalidCycle = 8,
    AlreadySubscribed = 9,
    SubscriptionPaused = 10,
    NotInitialized = 11,
}
