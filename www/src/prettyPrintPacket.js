import getAction from './getAction';
import getFamily from './getFamily';

export default function prettyPrintPacket({ action, family, timestamp, direction, data }) {
  const packet = document.createElement('code');
  packet.classList.add('packet');

  let directionStr = 'S->C';
  if (direction === 0) {
    packet.classList.add('client');
    directionStr = 'C->S';
  } else {
    packet.classList.add('server');
  }

  const header = document.createElement('span');
  header.classList.add('header');
  header.innerText = `${timestamp} [${directionStr}] ${getFamily(family)}_${getAction(action)}`;
  packet.appendChild(header);

  const stringBytes = [];
  let lineLength = 0;
  for (const b of data) {
    if (isAlphaNumeric(b) || isPunctuation(b)) {
      stringBytes.push(b);
    } else {
      if (stringBytes.length > 5) {
        const string = document.createElement('span');
        string.classList.add('string');
        string.innerText = '"' + stringBytes.map((b) => String.fromCharCode(b)).join('') + '"';
        packet.appendChild(string);
        lineLength += stringBytes.length + 3;
        stringBytes.length = 0;
      } else {
        for (const sb of stringBytes) {
          const byte = createByte(sb);
          packet.appendChild(byte);
          stringBytes.length = 0;
          lineLength += 3;
        }

        if (lineLength >= 120) {
          const br = document.createElement('span');
          br.classList.add('br');
          packet.appendChild(br);
          lineLength = 0;
        }

        const byte = createByte(b);
        packet.appendChild(byte);
        lineLength += 3;
      }
    }
  }

  if (lineLength >= 120) {
    const br = document.createElement('span');
    br.classList.add('br');
    packet.appendChild(br);
    lineLength = 0;
  }

  if (stringBytes.length > 5) {
    const string = document.createElement('span');
    string.classList.add('string');
    string.innerText = '"' + stringBytes.map((b) => String.fromCharCode(b)).join('') + '"';
    packet.appendChild(string);
  } else if (stringBytes.length > 0) {
    for (const b of stringBytes) {
      const byte = createByte(b);
      packet.appendChild(byte);
    }
  }

  return packet;
}

function createByte(b) {
  const byte = document.createElement('span');
  byte.classList.add('byte');
  byte.innerText = b.toString(16).toUpperCase().padStart(2, '0');

  switch (b) {
    case 0xfe:
      byte.classList.add('fe');
      break;
    case 0xff:
      byte.classList.add('ff');
      break;
  }

  return byte;
}

function isAlphaNumeric(byte) {
  return (byte >= 48 && byte <= 57) || (byte >= 65 && byte <= 90) || (byte >= 97 && byte <= 122);
}

function isPunctuation(byte) {
  return (
    (byte >= 32 && byte <= 47) ||
    (byte >= 58 && byte <= 64) ||
    (byte >= 91 && byte <= 96) ||
    (byte >= 123 && byte <= 126)
  );
}
