import { useMemo } from 'preact/hooks';
import { encode } from 'uqr';

interface Props {
  data: string;
  label: string;
  class?: string;
}

/**
 * Drawn in the browser, so a Wi-Fi password never leaves this device.
 * Always black on white with a quiet zone: cameras need both, in either theme.
 */
export function Qr({ data, label, class: className }: Props) {
  const { size, path } = useMemo(() => {
    const qr = encode(data, { ecc: 'M', border: 2 });
    let d = '';
    for (let y = 0; y < qr.size; y++) {
      for (let x = 0; x < qr.size; x++) {
        if (qr.data[y]?.[x]) d += `M${x} ${y}h1v1h-1z`;
      }
    }
    return { size: qr.size, path: d };
  }, [data]);

  return (
    <svg
      class={className ? `qr ${className}` : 'qr'}
      viewBox={`0 0 ${size} ${size}`}
      shape-rendering="crispEdges"
      role="img"
      aria-label={label}
    >
      <rect width={size} height={size} fill="#fff" />
      <path d={path} fill="#000" />
    </svg>
  );
}
