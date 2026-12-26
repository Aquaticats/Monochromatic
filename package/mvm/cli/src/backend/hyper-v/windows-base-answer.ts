/**
 The Autounattend.xml answer file and small ISO that install Windows Server
 2025 Standard Evaluation into one Hyper-V machine without a person and without
 a click: GPT partitions for a generation 2 machine, the edition by WIM index,
 the Administrator account with the base's own password and auto-logon once.

 @module
 */

import { createIso, } from '../../iso9660.ts';
import { COMPONENT_ATTRS, } from '../../autounattend-virtio.ts';

//region Constants

/**
 Volume label of the answer ISO, so the install script can tell the two DVDs
 apart.
 */
const ANSWER_VOLUME_ID = 'MVMANSWER';

/**
 WIM image index 1 of the evaluation ISO: Server Core, the edition the
 evidence page installed and found PowerShell Direct in.
 */
const EVALUATION_IMAGE_INDEX = 1;

/**
 Attribute string shared by every unattended component.
 */
const COMPONENT = COMPONENT_ATTRS;

//endregion Constants

//region XML

/**
 Generates the answer file for a Hyper-V generation 2 install of the
 evaluation edition.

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
  <settings pass="windowsPE">
    <component name="Microsoft-Windows-International-Core-WinPE" ${COMPONENT}>
      <SetupUILanguage>
        <UILanguage>en-US</UILanguage>
      </SetupUILanguage>
      <InputLocale>en-US</InputLocale>
      <SystemLocale>en-US</SystemLocale>
      <UILanguage>en-US</UILanguage>
      <UserLocale>en-US</UserLocale>
    </component>
    <component name="Microsoft-Windows-Setup" ${COMPONENT}>
      <DiskConfiguration>
        <WillShowUI>OnError</WillShowUI>
        <Disk wcm:action="add">
          <DiskID>0</DiskID>
          <WillWipeDisk>true</WillWipeDisk>
          <CreatePartitions>
            <CreatePartition wcm:action="add">
              <Order>1</Order>
              <Size>100</Size>
              <Type>EFI</Type>
            </CreatePartition>
            <CreatePartition wcm:action="add">
              <Order>2</Order>
              <Size>16</Size>
              <Type>MSR</Type>
            </CreatePartition>
            <CreatePartition wcm:action="add">
              <Order>3</Order>
              <Extend>true</Extend>
              <Type>Primary</Type>
            </CreatePartition>
          </CreatePartitions>
          <ModifyPartitions>
            <ModifyPartition wcm:action="add">
              <Order>1</Order>
              <PartitionID>1</PartitionID>
              <Format>FAT32</Format>
              <Label>System</Label>
            </ModifyPartition>
            <ModifyPartition wcm:action="add">
              <Order>2</Order>
              <PartitionID>2</PartitionID>
            </ModifyPartition>
            <ModifyPartition wcm:action="add">
              <Order>3</Order>
              <PartitionID>3</PartitionID>
              <Format>NTFS</Format>
              <Label>Windows</Label>
              <Letter>C</Letter>
            </ModifyPartition>
          </ModifyPartitions>
        </Disk>
      </DiskConfiguration>
      <ImageInstall>
        <OSImage>
          <InstallFrom>
            <MetaData wcm:action="add">
              <Key>/IMAGE/INDEX</Key>
              <Value>${String(EVALUATION_IMAGE_INDEX,)}</Value>
            </MetaData>
          </InstallFrom>
          <InstallTo>
            <DiskID>0</DiskID>
            <PartitionID>3</PartitionID>
          </InstallTo>
        </OSImage>
      </ImageInstall>
      <UserData>
        <AcceptEula>true</AcceptEula>
      </UserData>
    </component>
  </settings>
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

/**
 Packs the answer file into ISO bytes the machine's second DVD drive boots
 Windows Setup from.

 @param hostname - computer name the guest gets

 @param password - Administrator password

 @returns ISO bytes

 @example
 ```ts
 const iso = windowsBaseAnswerIso({ hostname: 'mvm-windows-base', password: 'abc' });
 ```
 */
export function windowsBaseAnswerIso({
  hostname,
  password,
}: {
  readonly hostname: string;
  readonly password: string;
},): Uint8Array {
  /**
   Text encoder for the answer file.
   */
  const encoder = new TextEncoder();
  return createIso({
    files: [
      {
        data: encoder.encode(
          windowsBaseAnswerFile({
            hostname,
            password,
          },),
        ),
        name: 'Autounattend.xml',
      },
    ],
    volumeId: ANSWER_VOLUME_ID,
  },);
}

//endregion XML
