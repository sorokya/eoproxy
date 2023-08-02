import '../css/style.css';
import getNpc from './getNpc';
import getItem from './getItem';
import getMap from './getMap';
import { inRange } from './distance';
import prettyPrintPacket from './prettyPrintPacket';
import getFamily from './getFamily';
import getAction from './getAction';

window.onload = function() {
  const ws = new WebSocket('ws://localhost:8079');
  const app = new App(ws);

  ws.onmessage = function(event) {
    if (event.data) {
      const message = JSON.parse(event.data);
      const messageType = Object.keys(message)[0];
      const data = message[messageType];
      switch (messageType) {
        case 'SetPlayerId':
          app.setPlayerId(data.id);
          break;
        case 'SetMapId':
          app.setMap(data.id);
          break;
        case 'SetNearbyInfo':
          app.setNearby(data);
          break;
        case 'CharacterMove':
          app.moveCharacter(data.id, data.x, data.y);
          break;
        case 'NpcMove':
          app.moveNpc(data.index, data.x, data.y);
          break;
        case 'AddNpc':
          app.addNpc(data);
          break;
        case 'AddCharacter':
          app.addCharacter(data);
          break;
        case 'AddItem':
          app.addItem(data);
          break;
        case 'RemoveCharacter':
          app.removeCharacter(data);
          break;
        case 'NpcTakeHit':
          app.npcTakeHit(data);
          break;
        case 'NpcDie':
          app.killNpc(data);
          break;
        case 'RemoveItem':
          app.removeItem(data);
          break;
        case 'LogPacket':
          app.logPacket(data);
          break;
        case 'UpdateGatheringAmount':
          app.updateGatheringAmount(data);
          break;
        default:
          throw new Error(`Unhandled message: ${messageType}`);
      }
    }
  };
};

class App {
  constructor(ws) {
    this.ws = ws;
    this.playerId = 0;
    this.map = null;
    this.characters = [];
    this.npcs = [];
    this.items = [];
    this.gathering = [];
    this.characterTable = document.getElementById('character-table');
    this.npcTable = document.getElementById('npc-table');
    this.itemTable = document.getElementById('item-table');
    this.gatheringTable = document.getElementById('gathering-table');
    this.packetLog = document.getElementById('packet-log');
    this.packetDialog = document.getElementById('packet-dialog');
    this.destinationSelect = document.getElementById('destination');
    this.familySelect = document.getElementById('family');
    this.actionSelect = document.getElementById('action');
    this.txtPacketData = document.getElementById('packet');
    this.packetAutoScroll = true;

    this.populateFamilyOptions();
    this.populateActionOptions();

    document.getElementById('packet-clear').addEventListener('click', () => {
      this.packetLog.innerHTML = '';
    });

    document.getElementById('packet-auto-scroll').addEventListener('change', (e) => {
      this.packetAutoScroll = e.target.checked;
    });

    document.getElementById('btn-send-packet').addEventListener('click', (e) => {
      e.preventDefault();
      const packet = {
        action: parseInt(this.actionSelect.value, 10),
        family: parseInt(this.familySelect.value, 10),
        direction: this.destinationSelect.value === 'client' ? 1 : 0,
        playerId: this.playerId,
        data: this.txtPacketData.value
          .trim()
          .split(' ')
          .map((b) => {
            return parseInt(b, 16);
          }),
      };
      this.ws.send(
        JSON.stringify({
          SendPacket: packet,
        }),
      );
    });

    const headers = document.querySelectorAll('.list .header');
    headers.forEach((header) => {
      header.addEventListener('click', (e) => {
        if (
          e.target.id === 'packet-search' ||
          e.target.id === 'packet-clear' ||
          e.target.id === 'packet-auto-scroll' ||
          e.target.id === 'packet-auto-scroll-label'
        ) {
          return;
        }
        header.parentNode.classList.toggle('collapsed');
      });
    });

    setInterval(this.render.bind(this), 300);
  }

  populateFamilyOptions() {
    for (let i = 1; i <= 255; ++i) {
      const option = document.createElement('option');
      option.value = i;
      option.innerText = getFamily(i);
      this.familySelect.appendChild(option);
    }
  }

  populateActionOptions() {
    for (let i = 1; i <= 255; ++i) {
      const option = document.createElement('option');
      option.value = i;
      option.innerText = getAction(i);
      this.actionSelect.appendChild(option);
    }
  }

  logPacket(data) {
    const packet = prettyPrintPacket(data);

    packet.addEventListener('click', () => {
      this.destinationSelect.value = data.direction === 1 ? 'client' : 'server';
      this.familySelect.value = data.family;
      this.actionSelect.value = data.action;
      this.txtPacketData.value = data.data
        .map((b) => {
          return b.toString(16).toUpperCase().padStart(2, '0');
        })
        .join(' ');
      this.packetDialog.showModal();
    });

    this.packetLog.appendChild(packet);
    if (this.packetAutoScroll) {
      this.packetLog.scrollTop = this.packetLog.scrollHeight;
    }
  }

  setPlayerId(id) {
    this.playerId = id;
    this.characters = [];
    this.npcs = [];
    this.items = [];
    this.gathering = [];
    this.packetLog.innerHTML = '';
  }

  async setMap(id) {
    this.map = await getMap(id);
    this.characters = [];
    this.npcs = [];
    this.items = [];
    this.gathering = this.map.resources.map((_, i) => ({
      index: i,
      amount: 0,
    }));
  }

  setNearby(nearby) {
    this.characters = nearby.characters;
    this.npcs = nearby.npcs;
    this.items = nearby.items;
    this.gathering = this.map.resources.map((_, i) => ({
      index: i,
      amount: 0,
    }));

    nearby.gathering.forEach((g) => {
      if (this.gathering.length > g.index) {
        this.gathering[g.index].amount = g.amount;
      }
    });
  }

  updateGatheringAmount({ index, amount }) {
    if (this.gathering.length > index) {
      this.gathering[index].amount = amount;
    }
  }

  async addNpc(npc) {
    const existingIndex = this.npcs.findIndex((n) => n.index === npc.index);
    if (existingIndex !== -1) {
      this.npcs[existingIndex] = npc;
    } else {
      this.npcs.push(npc);
    }
  }

  npcTakeHit() { }

  killNpc(index) {
    const existingIndex = this.npcs.findIndex((n) => n.index === index);
    if (existingIndex !== -1) {
      this.npcs.splice(existingIndex, 1);
    }
  }

  addCharacter(character) {
    const existingIndex = this.characters.findIndex((c) => c.id === character.id);
    if (existingIndex !== -1) {
      this.characters[existingIndex] = character;
    } else {
      this.characters.push(character);
    }
  }

  removeCharacter(id) {
    const existingIndex = this.characters.findIndex((c) => c.id === id);
    if (existingIndex !== -1) {
      this.characters.splice(existingIndex, 1);
    }
  }

  removeItem(index) {
    const existingIndex = this.items.findIndex((i) => i.index === index);
    if (existingIndex !== -1) {
      this.items.splice(existingIndex, 1);
    }
  }

  addItem(item) {
    const existingIndex = this.items.findIndex((i) => i.id === item.id);
    if (existingIndex !== -1) {
      this.items[existingIndex] = item;
    } else {
      this.items.push(item);
    }
  }

  async moveCharacter(id, x, y) {
    const character = this.characters.find((c) => c.id === id);
    if (character) {
      character.x = x;
      character.y = y;
    }
  }

  async moveNpc(index, x, y) {
    const playerCharacter = this.characters.find((c) => c.id === this.playerId);
    if (!playerCharacter) {
      return;
    }

    const npc = this.npcs.find((n) => n.index === index);
    if (npc) {
      npc.x = x;
      npc.y = y;
    }
  }

  async render() {
    await Promise.all([
      this.renderCharacterList(),
      this.renderNpcList(),
      this.renderItemList(),
      this.renderGatheringList(),
    ]);
  }

  async renderCharacterList() {
    const playerCharacter = this.characters.find((c) => c.id === this.playerId);
    if (!playerCharacter) {
      return;
    }

    const characters = await Promise.all(
      this.characters
        .filter((c) => inRange(playerCharacter.x, playerCharacter.y, c.x, c.y))
        .map(async (c) => {
          const tr = document.createElement('tr');

          let td = document.createElement('td');
          td.innerText = c.id;
          tr.appendChild(td);

          const guildTag = `${c.guildTag !== '   ' ? ' ' : ''}${c.guildTag.trim()}`;
          td = document.createElement('td');
          td.innerText = `${c.name}${guildTag}`;
          tr.appendChild(td);

          td = document.createElement('td');
          td.innerText = c.level;
          tr.appendChild(td);

          td = document.createElement('td');
          if (c.id !== this.playerId) {
            const arrowImg = document.createElement('img');
            arrowImg.src = '/arrow.svg';
            arrowImg.classList.add('arrow');

            const dx = playerCharacter.x - c.x;
            const dy = playerCharacter.y - c.y;
            const angle = Math.atan2(dy, dx) - (90 * Math.PI) / 180;
            const distance = Math.floor(Math.abs(dx) + Math.abs(dy));
            arrowImg.style.transform = `rotate(${angle}rad)`;
            td.appendChild(arrowImg);

            const distanceSpan = document.createElement('span');
            distanceSpan.classList.add('distance');
            distanceSpan.innerText = distance;
            td.appendChild(distanceSpan);
          } else {
            td.innerText = `${c.x}, ${c.y}`;
          }
          tr.appendChild(td);
          return tr;
        }),
    );

    this.characterTable.replaceChildren(...characters);
  }

  async renderNpcList() {
    const playerCharacter = this.characters.find((c) => c.id === this.playerId);
    if (!playerCharacter) {
      return;
    }

    const children = await Promise.all(
      this.npcs
        .filter((n) => inRange(playerCharacter.x, playerCharacter.y, n.x, n.y))
        .map(async (n) => {
          const npc = await getNpc(n.id);
          const tr = document.createElement('tr');

          let td = document.createElement('td');
          td.innerText = n.index;
          tr.appendChild(td);

          td = document.createElement('td');
          td.innerText = npc.name;
          if (npc.level) {
            td.innerText += ' - ' + npc.level;
          }
          tr.appendChild(td);

          td = document.createElement('td');
          const arrowImg = document.createElement('img');
          arrowImg.src = '/arrow.svg';
          arrowImg.classList.add('arrow');

          const dx = playerCharacter.x - n.x;
          const dy = playerCharacter.y - n.y;
          const angle = Math.atan2(dy, dx) - (90 * Math.PI) / 180;
          const distance = Math.floor(Math.abs(dx) + Math.abs(dy));
          arrowImg.style.transform = `rotate(${angle}rad)`;
          td.appendChild(arrowImg);

          const distanceSpan = document.createElement('span');
          distanceSpan.classList.add('distance');
          distanceSpan.innerText = distance;
          td.appendChild(distanceSpan);
          tr.appendChild(td);

          return tr;
        }),
    );
    this.npcTable.replaceChildren(...children);
  }

  async renderItemList() {
    const playerCharacter = this.characters.find((c) => c.id === this.playerId);
    if (!playerCharacter) {
      return;
    }
    const children = await Promise.all(
      this.items
        .filter((i) => inRange(playerCharacter.x, playerCharacter.y, i.x, i.y))
        .map(async (i) => {
          const item = await getItem(i.id);
          const tr = document.createElement('tr');

          let td = document.createElement('td');
          td.innerText = i.index;
          tr.appendChild(td);

          td = document.createElement('td');
          td.innerText = item.name;
          tr.appendChild(td);

          td = document.createElement('td');
          const arrowImg = document.createElement('img');
          arrowImg.src = '/arrow.svg';
          arrowImg.classList.add('arrow');

          const dx = playerCharacter.x - i.x;
          const dy = playerCharacter.y - i.y;
          const angle = Math.atan2(dy, dx) - (90 * Math.PI) / 180;
          const distance = Math.floor(Math.abs(dx) + Math.abs(dy));
          arrowImg.style.transform = `rotate(${angle}rad)`;
          td.appendChild(arrowImg);

          const distanceSpan = document.createElement('span');
          distanceSpan.classList.add('distance');
          distanceSpan.innerText = distance;
          td.appendChild(distanceSpan);
          tr.appendChild(td);

          td = document.createElement('td');
          td.innerText = i.amount;
          tr.appendChild(td);

          return tr;
        }),
    );

    this.itemTable.replaceChildren(...children);
  }

  async renderGatheringList() {
    const playerCharacter = this.characters.find((c) => c.id === this.playerId);
    if (!playerCharacter) {
      return;
    }
    const children = await Promise.all(
      this.gathering.map(async (g) => {
        const tr = document.createElement('tr');
        const resource = this.map.resources[g.index];

        let item = await getItem(resource.itemId);

        let td = document.createElement('td');
        td.innerText = item.name;
        tr.appendChild(td);

        td = document.createElement('td');
        const arrowImg = document.createElement('img');
        arrowImg.src = '/arrow.svg';
        arrowImg.classList.add('arrow');

        const dx = playerCharacter.x - resource.x;
        const dy = playerCharacter.y - resource.y;
        const angle = Math.atan2(dy, dx) - (90 * Math.PI) / 180;

        const distance = Math.floor(Math.abs(dx) + Math.abs(dy));

        arrowImg.style.transform = `rotate(${angle}rad)`;

        td.appendChild(arrowImg);

        const distanceSpan = document.createElement('span');
        distanceSpan.classList.add('distance');
        distanceSpan.innerText = `${distance}`;
        td.appendChild(distanceSpan);
        tr.appendChild(td);

        td = document.createElement('td');
        td.innerText = g.amount;
        tr.appendChild(td);

        return tr;
      }),
    );

    this.gatheringTable.replaceChildren(...children);
  }
}
