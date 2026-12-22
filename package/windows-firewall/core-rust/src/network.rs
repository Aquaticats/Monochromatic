//! Whether Windows treats each connected network as public or private.

/// What:
///     `use windows::Win32::Networking::NetworkListManager::{ INetwork, INetworkListManager, NLM_ENUM_NETWORK_CONNECTED, NLM_NETWORK_CATEGORY_DOMAIN_AUTHENTICATED, NLM_NETWORK_CATEGORY_PRIVATE, NLM_NETWORK_CATEGORY_PUBLIC, NetworkListManager, };` imports `INetwork`,
///     `INetworkListManager`,
///     `NLM_ENUM_NETWORK_CONNECTED`,
///     `NLM_NETWORK_CATEGORY_DOMAIN_AUTHENTICATED`,
///     `NLM_NETWORK_CATEGORY_PRIVATE`,
///     `NLM_NETWORK_CATEGORY_PUBLIC`,
///     `NetworkListManager` from Microsoft's official `windows` crate binding for `windows::Win32::Networking::NetworkListManager`,
///     the same Win32 API the firewall itself uses.
/// Why:
///     This file needs `INetwork`,
///     `INetworkListManager`,
///     `NLM_ENUM_NETWORK_CONNECTED`,
///     `NLM_NETWORK_CATEGORY_DOMAIN_AUTHENTICATED`,
///     `NLM_NETWORK_CATEGORY_PRIVATE`,
///     `NLM_NETWORK_CATEGORY_PUBLIC`,
///     `NetworkListManager` for its job:
///     Whether Windows treats each connected network as public or private.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No built-in Node module; native FFI bindings to the same Win32 functions.
/// ```
use windows::Win32::Networking::NetworkListManager::{
    INetwork,
    INetworkListManager,
    NLM_ENUM_NETWORK_CONNECTED,
    NLM_NETWORK_CATEGORY_DOMAIN_AUTHENTICATED,
    NLM_NETWORK_CATEGORY_PRIVATE,
    NLM_NETWORK_CATEGORY_PUBLIC,
    NetworkListManager,
};
/// What:
///     `use windows::Win32::System::Com::{ CLSCTX_ALL, CoCreateInstance, };` imports `CLSCTX_ALL`,
///     `CoCreateInstance` from Microsoft's official `windows` crate binding for `windows::Win32::System::Com`,
///     the same Win32 API the firewall itself uses.
/// Why:
///     This file needs `CLSCTX_ALL`,
///     `CoCreateInstance` for its job:
///     Whether Windows treats each connected network as public or private.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No built-in Node module; native FFI bindings to the same Win32 functions.
/// ```
use windows::Win32::System::Com::{
    CLSCTX_ALL,
    CoCreateInstance,
};

/// What:
///     `use crate::backend_com::com_err;` imports `com_err` from the sibling module `crate::backend_com::com_err` inside this crate.
/// Why:
///     This file needs `com_err` for its job:
///     Whether Windows treats each connected network as public or private.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { com_err } from './backend_com';
/// ```
use crate::backend_com::com_err;
/// What:
///     `use crate::error::{ Result, WfwcError, };` imports `Result`,
///     `WfwcError` from the sibling module `crate::error` inside this crate.
/// Why:
///     This file needs `Result`,
///     `WfwcError` for its job:
///     Whether Windows treats each connected network as public or private.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Result, WfwcError } from './error';
/// ```
use crate::error::{
    Result,
    WfwcError,
};
/// What:
///     `use crate::model::Profiles;` imports `Profiles` from the sibling module `crate::model::Profiles` inside this crate.
/// Why:
///     This file needs `Profiles` for its job:
///     Whether Windows treats each connected network as public or private.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Profiles } from './model';
/// ```
use crate::model::Profiles;

/// One connected network.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct Network {
    /// The name Windows shows for it,
    /// such as the Wi-Fi name.
    pub name: String,
    /// The profile whose rules and defaults apply on it.
    pub profile: Profiles,
}

/// The connected networks with their COM objects.
///
/// COM must already be running on this thread,
/// which holding a `ComFirewall` guarantees.
fn objects() -> Result<Vec<(INetwork, Network)>> {
    // SAFETY: documented coclass, created in this thread's apartment.
    let manager: INetworkListManager =
        unsafe { CoCreateInstance(&NetworkListManager, None, CLSCTX_ALL) }
            .map_err(|e| return com_err("CoCreateInstance(NetworkListManager)", &e))?;
    // SAFETY: enumerator over connected networks.
    let list = unsafe { manager.GetNetworks(NLM_ENUM_NETWORK_CONNECTED) }
        .map_err(|e| return com_err("INetworkListManager::GetNetworks", &e))?;
    let mut found = Vec::new();
    loop {
        let mut item = [None];
        let mut fetched = 0u32;
        // SAFETY: one slot, and `fetched` says whether it was filled.
        unsafe { list.Next(&mut item, Some(&mut fetched)) }
            .map_err(|e| return com_err("IEnumNetworks::Next", &e))?;
        let Some(network) = item[0].take() else {
            break;
        };
        // SAFETY: property getters on a live interface.
        let (name, category) = unsafe {
            (
                network
                    .GetName()
                    .map_err(|e| return com_err("INetwork::GetName", &e))?,
                network
                    .GetCategory()
                    .map_err(|e| return com_err("INetwork::GetCategory", &e))?,
            )
        };
        let profile = if category == NLM_NETWORK_CATEGORY_PRIVATE {
            Profiles::PRIVATE
        } else if category == NLM_NETWORK_CATEGORY_DOMAIN_AUTHENTICATED {
            Profiles::DOMAIN
        } else {
            Profiles::PUBLIC
        };
        found.push((
            network,
            Network {
                name: name.display().to_string(),
                profile,
            },
        ));
    }
    return Ok(found);
}

/// Every connected network.
pub fn connected() -> Result<Vec<Network>> {
    return Ok(objects()?
        .into_iter()
        .map(|(_, network)| return network)
        .collect());
}

/// Mark a connected network public or private.
/// `name` may be omitted when only one network is connected.
pub fn set_private(
    name: Option<&str>,
    private: bool,
) -> Result<Network> {
    let mut matches: Vec<(INetwork, Network)> = objects()?
        .into_iter()
        .filter(|(_, n)| {
            return name.is_none_or(|wanted| return n.name.eq_ignore_ascii_case(wanted));
        })
        .collect();
    if matches.len() != 1 {
        let names: Vec<String> = connected()?.into_iter().map(|n| return n.name).collect();
        return Err(WfwcError::Invalid(format!(
            "say which network, one of: {}",
            names.join(", ")
        )));
    }
    let (object, mut network) = matches.swap_remove(0);
    let category = if private {
        NLM_NETWORK_CATEGORY_PRIVATE
    } else {
        NLM_NETWORK_CATEGORY_PUBLIC
    };
    // SAFETY: property setter on a live interface.
    unsafe { object.SetCategory(category) }
        .map_err(|e| return com_err("INetwork::SetCategory", &e))?;
    network.profile = if private {
        Profiles::PRIVATE
    } else {
        Profiles::PUBLIC
    };
    return Ok(network);
}
