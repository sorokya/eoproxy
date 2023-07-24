const maps = JSON.parse(localStorage.getItem('maps')) || {};

export default async function getMap(id) {
  if (!maps[id]) {
    const response = await fetch(`https://api.eo-rs.dev/map/${id}`);
    if (!response.ok) {
      // try again in 1 sec
      await new Promise((resolve) => setTimeout(resolve, 1000));
      return getMap(id);
    }
    const data = await response.json();
    maps[id] = data;
    localStorage.setItem('maps', JSON.stringify(maps));
  }

  return maps[id];
}
