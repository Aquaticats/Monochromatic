/**
 PowerShell text that gives a Windows machine without a network a pretend network card.
 */

/**
 Adds the loopback card of Windows with an address and a gateway that answers nothing.

 Without any card a program fails before Windows asks its firewall, so nothing is refused.
 The text is the one under "A guest without a network card" in
 `package/windows-firewall/service-app/doc/what-was-measured-on-windows.md`,
 followed by a wait, because Windows says "Host unreachable" for about five seconds afterwards.
 */
export const ADD_PRETEND_NETWORK_CARD: string = String.raw`$ErrorActionPreference = 'Stop'
Add-Type -TypeDefinition @'
using System;
using System.Runtime.InteropServices;
public static class PretendCard {
  [StructLayout(LayoutKind.Sequential)] public struct Info { public int Size; public Guid Class; public uint Instance; public IntPtr Reserved; }
  [DllImport("setupapi.dll", SetLastError = true)] static extern IntPtr SetupDiCreateDeviceInfoList(ref Guid c, IntPtr w);
  [DllImport("setupapi.dll", SetLastError = true, CharSet = CharSet.Unicode)] static extern bool SetupDiCreateDeviceInfoW(IntPtr s, string n, ref Guid c, string d, IntPtr w, int f, ref Info i);
  [DllImport("setupapi.dll", SetLastError = true, CharSet = CharSet.Unicode)] static extern bool SetupDiSetDeviceRegistryPropertyW(IntPtr s, ref Info i, int p, byte[] b, int l);
  [DllImport("setupapi.dll", SetLastError = true)] static extern bool SetupDiCallClassInstaller(int f, IntPtr s, ref Info i);
  [DllImport("newdev.dll", SetLastError = true, CharSet = CharSet.Unicode)] static extern bool UpdateDriverForPlugAndPlayDevicesW(IntPtr w, string h, string inf, int f, out bool r);
  static void Must(bool ok, string what) { if (!ok) throw new Exception(what + ": " + new System.ComponentModel.Win32Exception(Marshal.GetLastWin32Error()).Message); }
  public static void Add() {
    Guid net = new Guid("4d36e972-e325-11ce-bfc1-08002be10318");
    IntPtr set = SetupDiCreateDeviceInfoList(ref net, IntPtr.Zero);
    Info info = new Info(); info.Size = Marshal.SizeOf(typeof(Info));
    Must(SetupDiCreateDeviceInfoW(set, "Net", ref net, null, IntPtr.Zero, 1, ref info), "create");
    byte[] id = System.Text.Encoding.Unicode.GetBytes("*msloop\0\0");
    Must(SetupDiSetDeviceRegistryPropertyW(set, ref info, 1, id, id.Length), "id");
    Must(SetupDiCallClassInstaller(0x19, set, ref info), "register");
    bool restart;
    Must(UpdateDriverForPlugAndPlayDevicesW(IntPtr.Zero, "*msloop", Environment.ExpandEnvironmentVariables("%WINDIR%\\INF\\netloop.inf"), 1, out restart), "driver");
  }
}
'@
[PretendCard]::Add()
$t = Get-Date
do { Start-Sleep -Milliseconds 300; $card = Get-NetAdapter -IncludeHidden -ErrorAction SilentlyContinue | Where-Object InterfaceDescription -match 'KM-TEST' } until ($card -or ((Get-Date) - $t).TotalSeconds -gt 30)
New-NetIPAddress -InterfaceIndex $card.ifIndex -IPAddress 192.168.1.20 -PrefixLength 24 -DefaultGateway 192.168.1.1 | Out-Null
New-NetNeighbor -InterfaceIndex $card.ifIndex -IPAddress 192.168.1.1 -LinkLayerAddress 02-00-00-00-00-01 -State Permanent | Out-Null
Start-Sleep -Seconds 8`;
