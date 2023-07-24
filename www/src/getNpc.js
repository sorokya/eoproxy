const npcs = JSON.parse(localStorage.getItem('npcs')) || {};

export default async function getNpc(id) {
  if (!npcs[id]) {
    const response = await fetch(`https://api.eo-rs.dev/npc/${id}`);
    if (!response.ok) {
      // try again in 1 sec
      await new Promise((resolve) => setTimeout(resolve, 1000));
      return getNpc(id);
    }
    const data = await response.json();
    npcs[id] = data;
    localStorage.setItem('npcs', JSON.stringify(npcs));
  }

  return npcs[id];
}
