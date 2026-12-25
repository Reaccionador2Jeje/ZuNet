#include <QtWidgets>
#include <QtNetwork>
#include <QJsonDocument>
#include <QJsonObject>
#include <QCryptographicHash>
#include <QtEndian>
int main(int argc,char**argv){
 QApplication app(argc,argv);
 QMainWindow w; w.setWindowTitle("ZuNet Navigator — AtDev"); w.resize(900,650);
 auto *view=new QTextBrowser; view->setOpenLinks(false); w.setCentralWidget(view);
 auto *bar=w.addToolBar("Navigation"); auto *back=bar->addAction("Back"); auto *forward=bar->addAction("Forward");
 auto *url=new QLineEdit("zu://atdev.zu"); bar->addWidget(url);
 auto *go=bar->addAction("Go"); auto *peer=new QLineEdit(qEnvironmentVariable("ZUNET_SOCKET","zunet.sock")); peer->setMaximumWidth(180); bar->addWidget(peer);
 auto *status=w.statusBar(); auto *sock=new QLocalSocket(&w); auto *timer=new QTimer(&w); timer->setSingleShot(true);
 QByteArray buffer; QUrl current; QStringList history; int pos=-1;
 auto load=[&](QString address,bool record){
   QUrl u(address);
   if(u.scheme()!="zu"||u.host().isEmpty()||peer->text().isEmpty()){status->showMessage("Invalid address or peer");return;}
   sock->abort(); buffer.clear(); current=u; url->setText(u.toString());
   if(record){while(history.size()>pos+1)history.removeLast();history.append(address);pos=history.size()-1;}
   status->showMessage("Connecting…"); timer->start(30000); sock->connectToServer(peer->text());
 };
 QObject::connect(sock,&QLocalSocket::connected,&w,[&]{
   QByteArray b="GET "+current.toEncoded(), frame(4,0);
   qToBigEndian<quint32>(b.size(),reinterpret_cast<uchar*>(frame.data())); sock->write(frame+b);
 });
 QObject::connect(sock,&QLocalSocket::readyRead,&w,[&]{
   buffer+=sock->readAll(); if(buffer.size()<5)return;
   auto n=qFromBigEndian<quint32>(reinterpret_cast<const uchar*>(buffer.constData()+1));
   if(n>8*1024*1024){sock->abort();timer->stop();status->showMessage("Frame too large");return;}
   if(buffer.size()<5+qsizetype(n))return;
   timer->stop(); auto data=buffer.mid(5,n); sock->disconnectFromServer();
   if(buffer.at(0)!=0){status->showMessage(QString::fromUtf8(data));return;}
   view->document()->setBaseUrl(current); view->setHtml(QString::fromUtf8(data));status->showMessage("Loaded via Rust core");
 });
 QObject::connect(timer,&QTimer::timeout,&w,[&]{sock->abort();status->showMessage("Connection timed out");});
 QObject::connect(sock,&QLocalSocket::errorOccurred,&w,[&](auto){timer->stop();status->showMessage(sock->errorString());});
 QObject::connect(go,&QAction::triggered,&w,[&]{load(url->text(),true);});
 QObject::connect(url,&QLineEdit::returnPressed,&w,[&]{load(url->text(),true);});
 QObject::connect(view,&QTextBrowser::anchorClicked,&w,[&](const QUrl& u){load(current.resolved(u).toString(),true);});
 QObject::connect(back,&QAction::triggered,&w,[&]{if(pos>0)load(history.at(--pos),false);});
 QObject::connect(forward,&QAction::triggered,&w,[&]{if(pos+1<history.size())load(history.at(++pos),false);});
 view->setHtml("<h1>ZuNet Navigator</h1><p>Start the Rust node and enter a registered zu:// address.</p>"); w.show(); return app.exec();
}
