export default function distance(x1, y1, x2, y2) {
  const dx = Math.abs(x1 - x2);
  const dy = Math.abs(y1 - y2);

  return Math.floor(dx + dy);
}

export function inRange(x1, y1, x2, y2) {
  const dist = distance(x1, y1, x2, y2);
  return dist < 17;
}
