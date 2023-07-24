const items = JSON.parse(localStorage.getItem('items')) || {};

export default async function getItem(id) {
  if (!items[id]) {
    const response = await fetch(`https://api.eo-rs.dev/item/${id}`);
    if (!response.ok) {
      // try again in 1 sec
      await new Promise((resolve) => setTimeout(resolve, 1000));
      return getItem(id);
    }

    const data = await response.json();
    items[id] = data;
    localStorage.setItem('items', JSON.stringify(items));
  }

  return items[id];
}
