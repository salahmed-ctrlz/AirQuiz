/** The `WIFI:` text that phone cameras turn into "join this network". */
export function wifiQrText(ssid: string, password: string): string {
  const escaped = (value: string) => value.replace(/([\\;,:"])/g, '\\$1');
  if (!password) return `WIFI:T:nopass;S:${escaped(ssid)};;`;
  return `WIFI:T:WPA;S:${escaped(ssid)};P:${escaped(password)};;`;
}
