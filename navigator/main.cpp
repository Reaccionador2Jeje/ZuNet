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
 auto *go=bar->addAction("Go"); auto *peer=new QLineEdit("127.0.0.1:7070"); peer->setMaximumWidth(180); bar->addWidget(peer);
 auto *status=w.statusBar(); auto *sock=new QTcpSocket(&w); auto *timer=new QTimer(&w); timer->setSingleShot(true);
 QByteArray buffer; QUrl current; QStringList history; int pos=-1;
 auto load=[&](QString address,bool record){
   QUrl u(address); QUrl endpoint("tcp://"+peer->text());
   if(u.scheme()!="zu"||u.host().isEmpty()||endpoint.host().isEmpty()||endpoint.port()<1||endpoint.port()>65535){status->showMessage("Invalid address or peer");return;}
   sock->abort(); buffer.clear(); current=u; url->setText(u.toString());
   if(record){while(history.size()>pos+1)history.removeLast();history.append(address);pos=history.size()-1;}
   status->showMessage("Connecting…"); timer->start(10000); sock->connectToHost(endpoint.host(),endpoint.port());
 };
 QObject::connect(sock,&QTcpSocket::connected,&w,[&]{
   QJsonObject q{{"version",1},{"name",current.host()},{"path",current.path()}};
   QByteArray b=QJsonDocument(q).toJson(QJsonDocument::Compact), frame(4,0);
   qToBigEndian<quint32>(b.size(),reinterpret_cast<uchar*>(frame.data())); sock->write(frame+b);
 });
 QObject::connect(sock,&QTcpSocket::readyRead,&w,[&]{
   buffer+=sock->readAll(); if(buffer.size()<4)return;
   auto n=qFromBigEndian<quint32>(reinterpret_cast<const uchar*>(buffer.constData()));
   if(n>8*1024*1024){sock->abort();timer->stop();status->showMessage("Frame too large");return;}
   if(buffer.size()<4+qsizetype(n))return;
   timer->stop(); auto r=QJsonDocument::fromJson(buffer.mid(4,n)).object(); sock->disconnectFromHost();
   if(r.contains("error")){status->showMessage(r.value("error").toString());return;}
   auto data=QByteArray::fromBase64(r.value("data").toString().toLatin1());
   if(QCryptographicHash::hash(data,QCryptographicHash::Sha256).toHex()!=r.value("sha256").toString().toLatin1()){status->showMessage("Checksum mismatch");return;}
   view->document()->setBaseUrl(current); view->setHtml(QString::fromUtf8(data));status->showMessage("Loaded via ZNP v1");
 });
 QObject::connect(timer,&QTimer::timeout,&w,[&]{sock->abort();status->showMessage("Connection timed out");});
 QObject::connect(sock,&QTcpSocket::errorOccurred,&w,[&](auto){timer->stop();status->showMessage(sock->errorString());});
 QObject::connect(go,&QAction::triggered,&w,[&]{load(url->text(),true);});
 QObject::connect(url,&QLineEdit::returnPressed,&w,[&]{load(url->text(),true);});
 QObject::connect(view,&QTextBrowser::anchorClicked,&w,[&](const QUrl& u){load(current.resolved(u).toString(),true);});
 QObject::connect(back,&QAction::triggered,&w,[&]{if(pos>0)load(history.at(--pos),false);});
 QObject::connect(forward,&QAction::triggered,&w,[&]{if(pos+1<history.size())load(history.at(++pos),false);});
 view->setHtml("<h1>ZuNet Navigator</h1><p>Enter a zu:// address and a peer to begin.</p>"); w.show(); return app.exec();
}
