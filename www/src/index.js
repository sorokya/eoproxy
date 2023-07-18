import '../css/style.css';
import getItemName from './getItemName';
import getNpcName from './getNpcName';

window.onload = function() {
  const app = new App();

  const ws = new WebSocket('ws://localhost:8079');

  ws.onmessage = function(event) {
    if (event.data) {
      const message = JSON.parse(event.data);
      const messageType = Object.keys(message)[0];
      const data = message[messageType];
      console.log(messageType, data);
      switch (messageType) {
        case 'SetPlayerId':
          app.setPlayerId(data.id);
          break;
        case 'SetNearbyInfo':
          app.setNearby(data);
          break;
        default:
          throw new Error(`Unhandled message: ${messageType}`);
      }
    }
  };
};

class App {
  constructor() {
    this.playerId = 0;
    this.playerCharacter = null;
    this.characters = [];
    this.npcs = [];
    this.items = [];
    this.gathering = [];
    this.characterList = document.getElementById('character-list');
    this.npcList = document.getElementById('npc-list');
    this.itemList = document.getElementById('item-list');
    this.gatheringList = document.getElementById('gathering-list');
  }

  setPlayerId(id) {
    this.playerId = id;
  }

  setNearby(nearby) {
    this.playerCharacter = nearby.characters.find((c) => c.id === this.playerId);
    this.characters = nearby.characters.filter((c) => c.id !== this.playerId);
    this.npcs = nearby.npcs;
    this.items = nearby.items;
    this.gathering = nearby.gathering;
    this.render();
  }

  render() {
    this.renderCharacterList();
    this.renderNpcList();
    this.renderItemList();
    this.renderGatheringList();
  }

  renderCharacterList() {
    this.characterList.replaceChildren(
      ...this.characters.map((c) => {
        const li = document.createElement('li');

        const header = document.createElement('div');
        header.classList.add('character-header');
        const guildTag = `${c.guildTag !== '   ' ? ' ' : ''}${c.guildTag.trim()}`;
        header.innerText = `${c.name}${guildTag} - ${c.id} - LVL ${c.level}`;

        li.appendChild(header);

        const body = document.createElement('div');
        body.classList.add('character-body');

        const position = document.createElement('div');
        position.classList.add('character-position');
        position.innerText = `${c.x}, ${c.y}`;
        body.appendChild(position);

        const health = document.createElement('div');
        health.classList.add('character-health');
        health.innerText = `${c.hp} / ${c.maxHP}`;
        body.appendChild(health);

        const mana = document.createElement('div');
        mana.classList.add('character-mana');
        mana.innerText = `${c.mp} / ${c.maxMP}`;
        body.appendChild(mana);

        li.appendChild(body);

        return li;
      }),
    );
  }

  renderNpcList() {
    this.npcList.replaceChildren(
      ...this.npcs.map((n) => {
        const li = document.createElement('li');

        const header = document.createElement('div');
        header.classList.add('npc-header');
        header.innerText = `${getNpcName(n.id)} (${n.index})`;
        li.appendChild(header);

        const position = document.createElement('div');
        position.classList.add('npc-position');
        position.innerText = `${n.x}, ${n.y}`;
        li.appendChild(position);

        return li;
      }),
    );
  }

  renderItemList() {
    this.itemList.replaceChildren(
      ...this.items.map((i) => {
        const li = document.createElement('li');

        const header = document.createElement('div');
        header.classList.add('item-header');
        header.innerText = `${getItemName(i.id)} (${i.index})`;
        li.appendChild(header);

        const position = document.createElement('div');
        position.classList.add('item-position');
        position.innerText = `${i.x}, ${i.y}`;
        li.appendChild(position);

        return li;
      }),
    );
  }

  renderGatheringList() {
    this.gatheringList.replaceChildren(
      ...this.gathering.map((g) => {
        const li = document.createElement('li');
        li.innerText = `${g.index} - ${g.amount}`;
        return li;
      }),
    );
  }
}
