/**
 The answer file applied into the Windows image at
 `Windows\Panther\unattend.xml`: the specialize and oobeSystem passes name the
 computer, the Administrator account with the base's own password and one
 auto-logon. Windows Setup's windowsPE pass is absent because mvm applies the
 image with DISM and never boots Windows Setup.

 @module
 */

import { COMPONENT_ATTRS, } from '../../autounattend-virtio.ts';

//region Constants

/**
 Attribute string shared by every unattended component.
 */
const COMPONENT = COMPONENT_ATTRS;

//endregion Constants

//region XML

/**
 Generates the answer file written into the Windows partition of a base disk.

 @param hostname - computer name the guest gets

 @param password - Administrator password, literal in the file, which lives on
 the local disk and no longer on the host once the base stands

 @returns XML text

 @example
 ```ts
 windowsBaseAnswerFile({ hostname: 'mvm-windows-base', password: 'abc' });
 ```
 */
export function windowsBaseAnswerFile({
  hostname,
  password,
}: {
  readonly hostname: string;
  readonly password: string;
},): string {
  return `<?xml version="1.0" encoding="utf-8"?>
<unattend xmlns="urn:schemas-microsoft-com:unattend">
  <settings pass="specialize">
    <component name="Microsoft-Windows-Shell-Setup" ${COMPONENT}>
      <ComputerName>${hostname}</ComputerName>
      <TimeZone>UTC</TimeZone>
    </component>
  </settings>
  <settings pass="oobeSystem">
    <component name="Microsoft-Windows-Shell-Setup" ${COMPONENT}>
      <OOBE>
        <HideEULAPage>true</HideEULAPage>
        <HideLocalAccountScreen>true</HideLocalAccountScreen>
        <HideOnlineAccountScreens>true</HideOnlineAccountScreens>
        <HideWirelessSetupInOOBE>true</HideWirelessSetupInOOBE>
        <ProtectYourPC>3</ProtectYourPC>
      </OOBE>
      <UserAccounts>
        <AdministratorPassword>
          <Value>${password}</Value>
          <PlainText>true</PlainText>
        </AdministratorPassword>
      </UserAccounts>
      <AutoLogon>
        <Enabled>true</Enabled>
        <Username>Administrator</Username>
        <Password>
          <Value>${password}</Value>
          <PlainText>true</PlainText>
        </Password>
        <LogonCount>1</LogonCount>
      </AutoLogon>
    </component>
  </settings>
</unattend>
`;
}

//endregion XML
