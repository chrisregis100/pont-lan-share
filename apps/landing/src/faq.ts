export interface FaqEntry {
  id: string;
  question: string;
  answer: string;
}

export const FAQ: readonly FaqEntry[] = [
  {
    id: "gratuit",
    question: "Pont est-il gratuit ?",
    answer:
      "Oui. Pas de compte, pas de pub, pas d’abonnement. La licence est MIT.",
  },
  {
    id: "internet",
    question: "Faut-il une connexion internet ?",
    answer:
      "Non pour transférer. Tes appareils doivent être sur le même réseau local, en général le même Wi‑Fi. Pont n’a pas de serveur à joindre.",
  },
  {
    id: "appareils",
    question: "Quels appareils sont pris en charge ?",
    answer:
      "Windows, macOS, Linux et Android ont une application. Un téléphone sans Pont, iPhone compris, envoie et reçoit depuis son navigateur en scannant le QR.",
  },
  {
    id: "securite",
    question: "Est-ce que c’est sécurisé ?",
    answer:
      "Les fichiers restent sur ton réseau\u202F: pas de serveur, aucune donnée collectée. Entre deux applications, le transfert est en HTTPS avec un certificat auto-signé, et un code à 4\u00A0caractères s’affiche des deux côtés pour que tu vérifies l’appareil. La page du navigateur est en HTTP sur le réseau local, avec un jeton dans l’adresse.",
  },
  {
    id: "avertissement",
    question: "Pourquoi Windows ou macOS affiche un avertissement ?",
    answer:
      "Les installeurs ne sont pas signés avec un certificat d’éditeur payant. Si Windows SmartScreen s’affiche, clique sur « Informations complémentaires », puis « Exécuter quand même ». Sous macOS, fais un clic droit sur Pont dans Applications, puis Ouvrir. Tu peux aussi, dans le Terminal, lancer xattr -dr com.apple.quarantine /Applications/Pont.app.",
  },
  {
    id: "iphone",
    question: "Pont existe-t-il sur iPhone ?",
    answer:
      "Pas encore comme application. Un binaire iPhone exige un compte Apple Developer payant, et Pont ne l’a pas. En attendant, l’iPhone ouvre la page de partage dans Safari via le QR, sans rien installer.",
  },
  {
    id: "taille",
    question: "Y a-t-il une taille maximale ?",
    answer:
      "Non. Pont ne fixe pas de limite\u202F: le fichier part par blocs de 64\u00A0Kio, sans être chargé en entier. Prévois assez d’espace disque. Entre deux applications, un envoi qui dépasse une heure est coupé.",
  },
  {
    id: "contribuer",
    question: "Comment contribuer ?",
    answer:
      "Le dépôt est sur GitHub, en licence MIT. Lis CONTRIBUTING.md, puis ouvre une issue pour un bug ou une idée.",
  },
];

export function faqPageJsonLd(): string {
  const data = {
    "@context": "https://schema.org",
    "@type": "FAQPage",
    mainEntity: FAQ.map((entry) => ({
      "@type": "Question",
      name: entry.question,
      acceptedAnswer: {
        "@type": "Answer",
        text: entry.answer,
      },
    })),
  };
  return JSON.stringify(data).replace(/</g, "\\u003c");
}
