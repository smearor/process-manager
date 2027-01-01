//! Contract-profile tool arguments - one type per `*_contract_profile`
//! tool.

mod apply_contract_profile_args;
mod delete_contract_profile_args;
mod get_contract_profile_args;
mod list_contract_profiles_args;
mod save_contract_profile_args;

pub use apply_contract_profile_args::ApplyContractProfileArgs;
pub use delete_contract_profile_args::DeleteContractProfileArgs;
pub use get_contract_profile_args::GetContractProfileArgs;
pub use list_contract_profiles_args::ListContractProfilesArgs;
pub use save_contract_profile_args::SaveContractProfileArgs;
