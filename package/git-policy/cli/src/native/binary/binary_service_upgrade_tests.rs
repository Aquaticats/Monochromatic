//! What:
//!  Nothing at all,
//! until the round that deletes provisioning deletes this file.
//! Why:
//!  This file held one control:
//!  the upgrade from the 0.5.4 release run with that release's own service program.
//!  The round that retired an earlier release's units in the base start moved that control into
//!  `binary/binary_service_earlier_release_units_tests.rs`,
//!  where its state is proved without provisioning and without the manager's bus,
//!  so no control lives here now.
//!  Round D2a deletes this file with the provisioning whose subject it was,
//!  and the module line in `binary/binary_tests.rs` goes with it.
