import { PontProvider, usePont } from "./state";
import {
  BootScreen,
  BottomNav,
  BrowserDialog,
  DirectScreen,
  FilesScreen,
  HistoryView,
  IncomingDialog,
  IpDialog,
  PickScreen,
  QrScreen,
  ReceiveView,
  ScanScreen,
  SendDesktop,
  SendMobile,
  SettingsView,
  SideNav,
  TextDialog,
  Toast,
  TransferPanel,
  TransferScreen,
  WelcomeScreen,
} from "./screens";

function Shell() {
  const pont = usePont();
  if (pont.booting || pont.bootError || !pont.settings) {
    return <BootScreen error={pont.bootError} />;
  }
  if (!pont.settings.welcomeDone) return <WelcomeScreen />;
  return (
    <div className="shell">
      {pont.desktop ? <Desktop /> : <Mobile />}
      <IncomingDialog />
      <IpDialog />
      <TextDialog />
      <BrowserDialog />
      {pont.desktop ? <TransferPanel /> : null}
      <Toast />
    </div>
  );
}

function Desktop() {
  const pont = usePont();
  const page = pont.page === "ip" || pont.page === "text" ? "send" : pont.page;
  return (
    <div className="desk">
      <SideNav />
      <main className="dmain">
        {page === "send" ? <SendDesktop /> : null}
        {page === "receive" ? <ReceiveView /> : null}
        {page === "history" ? <HistoryView /> : null}
        {page === "settings" ? <SettingsView /> : null}
        {page === "qr" ? <QrScreen /> : null}
        {page === "scan" ? <ScanScreen /> : null}
        {page === "direct" ? <DirectScreen /> : null}
      </main>
    </div>
  );
}

function Mobile() {
  const { page } = usePont();
  return (
    <>
      {page === "send" || page === "ip" || page === "text" ? <SendMobile /> : null}
      {page === "receive" ? <ReceiveView /> : null}
      {page === "history" ? <HistoryView /> : null}
      {page === "settings" ? <SettingsView /> : null}
      {page === "files" ? <FilesScreen /> : null}
      {page === "pick" ? <PickScreen /> : null}
      {page === "transfer" ? <TransferScreen /> : null}
      {page === "qr" ? <QrScreen /> : null}
      {page === "scan" ? <ScanScreen /> : null}
      {page === "direct" ? <DirectScreen /> : null}
      <BottomNav />
    </>
  );
}

export default function App() {
  return (
    <PontProvider>
      <Shell />
    </PontProvider>
  );
}
