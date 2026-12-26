(()=>{var Tu={debug:0,info:1,warn:2,error:3},h0=new Set(["apikey","apisecret","secret","clientsecret","token","accesstoken","refreshtoken","authtoken","idtoken","sessiontoken","bearertoken","password","passphrase","privatekey","credential","credentials","authorization"]),Eu="[redacted]",u0=8;function d0(t){return h0.has(t.toLowerCase().replace(/[_\-\s]/g,""))}function f0(t){if(typeof t!="object"||t===null)return!1;let e=Object.getPrototypeOf(t);return e===Object.prototype||e===null}function Io(t,e=0,i=new WeakSet){if(e>u0)return t;if(Array.isArray(t))return i.has(t)?"[circular]":(i.add(t),t.map(s=>Io(s,e+1,i)));if(!f0(t))return t;if(i.has(t))return"[circular]";i.add(t);let n={};for(let[s,r]of Object.entries(t))n[s]=d0(s)?Eu:Io(r,e+1,i);return n}var p0=class{config={level:"info",prefix:"[Kwami]"};setLevel(t){this.config.level=t}setPrefix(t){this.config.prefix=t}shouldLog(t){return Tu[t]>=Tu[this.config.level]}scrub(t){return t.map(e=>Io(e))}debug(...t){this.shouldLog("debug")&&console.debug(this.config.prefix,...this.scrub(t))}info(...t){this.shouldLog("info")&&console.info(this.config.prefix,...this.scrub(t))}warn(...t){this.shouldLog("warn")&&console.warn(this.config.prefix,...this.scrub(t))}error(...t){this.shouldLog("error")&&console.error(this.config.prefix,...this.scrub(t))}},rt=new p0;var Jn={LEFT:0,MIDDLE:1,RIGHT:2,ROTATE:0,DOLLY:1,PAN:2},Qn={ROTATE:0,PAN:1,DOLLY_PAN:2,DOLLY_ROTATE:3},rd=0,Ac=1,od=2;var io=1,Ua=2,hr=3,sn=0,ei=1,jt=2,Tn=0,ur=1,zt=2,Rc=3,Cc=4,ad=5;var ws=100,ld=101,cd=102,hd=103,ud=104,dd=200,fd=201,pd=202,md=203,Pc=204,Ic=205,gd=206,vd=207,yd=208,xd=209,_d=210,bd=211,Sd=212,Md=213,wd=214,oa=0,aa=1,la=2,Ys=3,ca=4,ha=5,ua=6,da=7,Dc=0,Td=1,Ed=2,Gi=0,no=1,so=2,ro=3,En=4,oo=5,ao=6,lo=7;var Lc=300,Ts=301,dr=302,Na=303,ka=304,Zs=1e3,Ti=1001,js=1002,Nt=1003,Fa=1004;var Es=1005;var Mt=1006,fr=1007;var yi=1008;var li=1009,Uc=1010,Nc=1011,pr=1012,za=1013,Ki=1014,$i=1015,Ot=1016,Oa=1017,Ba=1018,As=1020,kc=35902,Fc=35899,zc=1021,Oc=1022,ki=1023,xn=1026,An=1027,co=1028,Ha=1029,es=1030,Va=1031;var Ga=1033,ho=33776,uo=33777,fo=33778,po=33779,Wa=35840,Xa=35841,qa=35842,Ya=35843,Za=36196,ja=37492,Ka=37496,$a=37488,Ja=37489,mo=37490,Qa=37491,el=37808,tl=37809,il=37810,nl=37811,sl=37812,rl=37813,ol=37814,al=37815,ll=37816,cl=37817,hl=37818,ul=37819,dl=37820,fl=37821,pl=36492,ml=36494,gl=36495,vl=36283,yl=36284,go=36285,xl=36286;var _s=2300,Ks=2301,ra=2302,vc=2303,yc=2400,xc=2401,_c=2402;var Ad=3200;var Bc=0,Rd=1,xi="",mi="srgb",Nr="srgb-linear",kr="linear",ot="srgb";var vn=7680,_l=7681;var vo=519,Cd=512,Pd=513,Id=514,Hc=515,Dd=516,Ld=517,Vc=518,Gc=519,Ud=35044,bl=35048;var Wc="300 es",Vi=2e3,$s=2001;function m0(t){for(let e=t.length-1;e>=0;--e)if(t[e]>=65535)return!0;return!1}function g0(t){return ArrayBuffer.isView(t)&&!(t instanceof DataView)}function Fr(t){return document.createElementNS("http://www.w3.org/1999/xhtml",t)}function Nd(){let t=Fr("canvas");return t.style.display="block",t}var Au={},Js=null;function Xc(...t){let e="THREE."+t.shift();Js?Js("log",e,...t):console.log(e,...t)}function kd(t){let e=t[0];if(typeof e=="string"&&e.startsWith("TSL:")){let i=t[1];i&&i.isStackTrace?t[0]+=" "+i.getLocation():t[1]='Stack trace not available. Enable "THREE.Node.captureStackTrace" to capture stack traces.'}return t}function Ne(...t){t=kd(t);let e="THREE."+t.shift();if(Js)Js("warn",e,...t);else{let i=t[0];i&&i.isStackTrace?console.warn(i.getError(e)):console.warn(e,...t)}}function Fe(...t){t=kd(t);let e="THREE."+t.shift();if(Js)Js("error",e,...t);else{let i=t[0];i&&i.isStackTrace?console.error(i.getError(e)):console.error(e,...t)}}function Lr(...t){let e=t.join(" ");e in Au||(Au[e]=!0,Ne(...t))}function Fd(t,e,i){return new Promise(function(n,s){function r(){switch(t.clientWaitSync(e,t.SYNC_FLUSH_COMMANDS_BIT,0)){case t.WAIT_FAILED:s();break;case t.TIMEOUT_EXPIRED:setTimeout(r,i);break;default:n()}}setTimeout(r,i)})}var zd={[oa]:oa,[la]:ua,[ca]:ca,[Ys]:ha,[aa]:aa,[ua]:la,[da]:da,[ha]:Ys},Zi=class{addEventListener(e,i){this._listeners===void 0&&(this._listeners={});let n=this._listeners;n[e]===void 0&&(n[e]=[]),n[e].indexOf(i)===-1&&n[e].push(i)}hasEventListener(e,i){let n=this._listeners;return n===void 0?!1:n[e]!==void 0&&n[e].indexOf(i)!==-1}removeEventListener(e,i){let n=this._listeners;if(n===void 0)return;let s=n[e];if(s!==void 0){let r=s.indexOf(i);r!==-1&&s.splice(r,1)}}dispatchEvent(e){let i=this._listeners;if(i===void 0)return;let n=i[e.type];if(n!==void 0){e.target=this;let s=n.slice(0);for(let r=0,o=s.length;r<o;r++)s[r].call(this,e);e.target=null}}},ri=["00","01","02","03","04","05","06","07","08","09","0a","0b","0c","0d","0e","0f","10","11","12","13","14","15","16","17","18","19","1a","1b","1c","1d","1e","1f","20","21","22","23","24","25","26","27","28","29","2a","2b","2c","2d","2e","2f","30","31","32","33","34","35","36","37","38","39","3a","3b","3c","3d","3e","3f","40","41","42","43","44","45","46","47","48","49","4a","4b","4c","4d","4e","4f","50","51","52","53","54","55","56","57","58","59","5a","5b","5c","5d","5e","5f","60","61","62","63","64","65","66","67","68","69","6a","6b","6c","6d","6e","6f","70","71","72","73","74","75","76","77","78","79","7a","7b","7c","7d","7e","7f","80","81","82","83","84","85","86","87","88","89","8a","8b","8c","8d","8e","8f","90","91","92","93","94","95","96","97","98","99","9a","9b","9c","9d","9e","9f","a0","a1","a2","a3","a4","a5","a6","a7","a8","a9","aa","ab","ac","ad","ae","af","b0","b1","b2","b3","b4","b5","b6","b7","b8","b9","ba","bb","bc","bd","be","bf","c0","c1","c2","c3","c4","c5","c6","c7","c8","c9","ca","cb","cc","cd","ce","cf","d0","d1","d2","d3","d4","d5","d6","d7","d8","d9","da","db","dc","dd","de","df","e0","e1","e2","e3","e4","e5","e6","e7","e8","e9","ea","eb","ec","ed","ee","ef","f0","f1","f2","f3","f4","f5","f6","f7","f8","f9","fa","fb","fc","fd","fe","ff"],Ru=1234567,Xs=Math.PI/180,Qs=180/Math.PI;function mr(){let t=Math.random()*4294967295|0,e=Math.random()*4294967295|0,i=Math.random()*4294967295|0,n=Math.random()*4294967295|0;return(ri[t&255]+ri[t>>8&255]+ri[t>>16&255]+ri[t>>24&255]+"-"+ri[e&255]+ri[e>>8&255]+"-"+ri[e>>16&15|64]+ri[e>>24&255]+"-"+ri[i&63|128]+ri[i>>8&255]+"-"+ri[i>>16&255]+ri[i>>24&255]+ri[n&255]+ri[n>>8&255]+ri[n>>16&255]+ri[n>>24&255]).toLowerCase()}function je(t,e,i){return Math.max(e,Math.min(i,t))}function qc(t,e){return(t%e+e)%e}function v0(t,e,i,n,s){return n+(t-e)*(s-n)/(i-e)}function y0(t,e,i){return t!==e?(i-t)/(e-t):0}function Ur(t,e,i){return(1-i)*t+i*e}function x0(t,e,i,n){return Ur(t,e,1-Math.exp(-i*n))}function _0(t,e=1){return e-Math.abs(qc(t,e*2)-e)}function b0(t,e,i){return t<=e?0:t>=i?1:(t=(t-e)/(i-e),t*t*(3-2*t))}function S0(t,e,i){return t<=e?0:t>=i?1:(t=(t-e)/(i-e),t*t*t*(t*(t*6-15)+10))}function M0(t,e){return t+Math.floor(Math.random()*(e-t+1))}function w0(t,e){return t+Math.random()*(e-t)}function T0(t){return t*(.5-Math.random())}function E0(t){t!==void 0&&(Ru=t);let e=Ru+=1831565813;return e=Math.imul(e^e>>>15,e|1),e^=e+Math.imul(e^e>>>7,e|61),((e^e>>>14)>>>0)/4294967296}function A0(t){return t*Xs}function R0(t){return t*Qs}function C0(t){return t>0&&Number.isInteger(t)&&2**Math.round(Math.log2(t))===t}function P0(t){return Math.pow(2,Math.ceil(Math.log(t)/Math.LN2))}function Yc(t){return Math.pow(2,Math.floor(Math.log(t)/Math.LN2))}function I0(t,e,i,n,s){let r=Math.cos,o=Math.sin,a=r(i/2),l=o(i/2),c=r((e+n)/2),h=o((e+n)/2),d=r((e-n)/2),u=o((e-n)/2),f=r((n-e)/2),g=o((n-e)/2);switch(s){case"XYX":t.set(a*h,l*d,l*u,a*c);break;case"YZY":t.set(l*u,a*h,l*d,a*c);break;case"ZXZ":t.set(l*d,l*u,a*h,a*c);break;case"XZX":t.set(a*h,l*g,l*f,a*c);break;case"YXY":t.set(l*f,a*h,l*g,a*c);break;case"ZYZ":t.set(l*g,l*f,a*h,a*c);break;default:Ne("MathUtils: .setQuaternionFromProperEuler() encountered an unknown order: "+s)}}function Zc(t){switch(t.constructor){case Uint32Array:return 4294967295;case Uint16Array:return 65535;case Uint8Array:case Uint8ClampedArray:return 255;case Int32Array:return 2147483647;case Int16Array:return 32767;case Int8Array:return 127;default:return}}function Od(t,e){if(e.constructor===Float32Array)return t;let i=Zc(e);if(i===void 0)throw new Error("THREE.MathUtils: Invalid component type.");return Math.max(t/i,-1)}function Bd(t,e){if(e.constructor===Float32Array)return t;let i=Zc(e);if(i===void 0)throw new Error("THREE.MathUtils: Invalid component type.");return Math.round(t*i)}var Be={DEG2RAD:Xs,RAD2DEG:Qs,generateUUID:mr,clamp:je,euclideanModulo:qc,mapLinear:v0,inverseLerp:y0,lerp:Ur,damp:x0,pingpong:_0,smoothstep:b0,smootherstep:S0,randInt:M0,randFloat:w0,randFloatSpread:T0,seededRandom:E0,degToRad:A0,radToDeg:R0,isPowerOfTwo:C0,ceilPowerOfTwo:P0,floorPowerOfTwo:Yc,setQuaternionFromProperEuler:I0,normalize:Bd,denormalize:Od},oe=class{static{this.prototype.isVector2=!0}constructor(e=0,i=0){this.x=e,this.y=i}get width(){return this.x}set width(e){this.x=e}get height(){return this.y}set height(e){this.y=e}set(e,i){return this.x=e,this.y=i,this}setScalar(e){return this.x=e,this.y=e,this}setX(e){return this.x=e,this}setY(e){return this.y=e,this}setComponent(e,i){switch(e){case 0:this.x=i;break;case 1:this.y=i;break;default:throw new Error("THREE.Vector2: index is out of range: "+e)}return this}getComponent(e){switch(e){case 0:return this.x;case 1:return this.y;default:throw new Error("THREE.Vector2: index is out of range: "+e)}}clone(){return new this.constructor(this.x,this.y)}copy(e){return this.x=e.x,this.y=e.y,this}add(e){return this.x+=e.x,this.y+=e.y,this}addScalar(e){return this.x+=e,this.y+=e,this}addVectors(e,i){return this.x=e.x+i.x,this.y=e.y+i.y,this}addScaledVector(e,i){return this.x+=e.x*i,this.y+=e.y*i,this}sub(e){return this.x-=e.x,this.y-=e.y,this}subScalar(e){return this.x-=e,this.y-=e,this}subVectors(e,i){return this.x=e.x-i.x,this.y=e.y-i.y,this}multiply(e){return this.x*=e.x,this.y*=e.y,this}multiplyScalar(e){return this.x*=e,this.y*=e,this}divide(e){return this.x/=e.x,this.y/=e.y,this}divideScalar(e){return this.multiplyScalar(1/e)}applyMatrix3(e){let i=this.x,n=this.y,s=e.elements;return this.x=s[0]*i+s[3]*n+s[6],this.y=s[1]*i+s[4]*n+s[7],this}min(e){return this.x=Math.min(this.x,e.x),this.y=Math.min(this.y,e.y),this}max(e){return this.x=Math.max(this.x,e.x),this.y=Math.max(this.y,e.y),this}clamp(e,i){return this.x=je(this.x,e.x,i.x),this.y=je(this.y,e.y,i.y),this}clampScalar(e,i){return this.x=je(this.x,e,i),this.y=je(this.y,e,i),this}clampLength(e,i){let n=this.length();return this.divideScalar(n||1).multiplyScalar(je(n,e,i))}floor(){return this.x=Math.floor(this.x),this.y=Math.floor(this.y),this}ceil(){return this.x=Math.ceil(this.x),this.y=Math.ceil(this.y),this}round(){return this.x=Math.round(this.x),this.y=Math.round(this.y),this}roundToZero(){return this.x=Math.trunc(this.x),this.y=Math.trunc(this.y),this}negate(){return this.x=-this.x,this.y=-this.y,this}dot(e){return this.x*e.x+this.y*e.y}cross(e){return this.x*e.y-this.y*e.x}lengthSq(){return this.x*this.x+this.y*this.y}length(){return Math.sqrt(this.x*this.x+this.y*this.y)}manhattanLength(){return Math.abs(this.x)+Math.abs(this.y)}normalize(){return this.divideScalar(this.length()||1)}angle(){return Math.atan2(-this.y,-this.x)+Math.PI}angleTo(e){let i=Math.sqrt(this.lengthSq()*e.lengthSq());if(i===0)return Math.PI/2;let n=this.dot(e)/i;return Math.acos(je(n,-1,1))}distanceTo(e){return Math.sqrt(this.distanceToSquared(e))}distanceToSquared(e){let i=this.x-e.x,n=this.y-e.y;return i*i+n*n}manhattanDistanceTo(e){return Math.abs(this.x-e.x)+Math.abs(this.y-e.y)}setLength(e){return this.normalize().multiplyScalar(e)}lerp(e,i){return this.x+=(e.x-this.x)*i,this.y+=(e.y-this.y)*i,this}lerpVectors(e,i,n){return this.x=e.x+(i.x-e.x)*n,this.y=e.y+(i.y-e.y)*n,this}equals(e){return e.x===this.x&&e.y===this.y}fromArray(e,i=0){return this.x=e[i],this.y=e[i+1],this}toArray(e=[],i=0){return e[i]=this.x,e[i+1]=this.y,e}fromBufferAttribute(e,i){return this.x=e.getX(i),this.y=e.getY(i),this}rotateAround(e,i){let n=Math.cos(i),s=Math.sin(i),r=this.x-e.x,o=this.y-e.y;return this.x=r*n-o*s+e.x,this.y=r*s+o*n+e.y,this}random(){return this.x=Math.random(),this.y=Math.random(),this}*[Symbol.iterator](){yield this.x,yield this.y}},vi=class{constructor(e=0,i=0,n=0,s=1){this.isQuaternion=!0,this._x=e,this._y=i,this._z=n,this._w=s}static slerpFlat(e,i,n,s,r,o,a){let l=n[s+0],c=n[s+1],h=n[s+2],d=n[s+3],u=r[o+0],f=r[o+1],g=r[o+2],y=r[o+3];if(d!==y||l!==u||c!==f||h!==g){let m=l*u+c*f+h*g+d*y;m<0&&(u=-u,f=-f,g=-g,y=-y,m=-m);let p=1-a;if(m<.9995){let x=Math.acos(m),E=Math.sin(x);p=Math.sin(p*x)/E,a=Math.sin(a*x)/E,l=l*p+u*a,c=c*p+f*a,h=h*p+g*a,d=d*p+y*a}else{l=l*p+u*a,c=c*p+f*a,h=h*p+g*a,d=d*p+y*a;let x=1/Math.sqrt(l*l+c*c+h*h+d*d);l*=x,c*=x,h*=x,d*=x}}e[i]=l,e[i+1]=c,e[i+2]=h,e[i+3]=d}static multiplyQuaternionsFlat(e,i,n,s,r,o){let a=n[s],l=n[s+1],c=n[s+2],h=n[s+3],d=r[o],u=r[o+1],f=r[o+2],g=r[o+3];return e[i]=a*g+h*d+l*f-c*u,e[i+1]=l*g+h*u+c*d-a*f,e[i+2]=c*g+h*f+a*u-l*d,e[i+3]=h*g-a*d-l*u-c*f,e}get x(){return this._x}set x(e){this._x=e,this._onChangeCallback()}get y(){return this._y}set y(e){this._y=e,this._onChangeCallback()}get z(){return this._z}set z(e){this._z=e,this._onChangeCallback()}get w(){return this._w}set w(e){this._w=e,this._onChangeCallback()}set(e,i,n,s){return this._x=e,this._y=i,this._z=n,this._w=s,this._onChangeCallback(),this}clone(){return new this.constructor(this._x,this._y,this._z,this._w)}copy(e){return this._x=e.x,this._y=e.y,this._z=e.z,this._w=e.w,this._onChangeCallback(),this}setFromEuler(e,i=!0){let n=e._x,s=e._y,r=e._z,o=e._order,a=Math.cos,l=Math.sin,c=a(n/2),h=a(s/2),d=a(r/2),u=l(n/2),f=l(s/2),g=l(r/2);switch(o){case"XYZ":this._x=u*h*d+c*f*g,this._y=c*f*d-u*h*g,this._z=c*h*g+u*f*d,this._w=c*h*d-u*f*g;break;case"YXZ":this._x=u*h*d+c*f*g,this._y=c*f*d-u*h*g,this._z=c*h*g-u*f*d,this._w=c*h*d+u*f*g;break;case"ZXY":this._x=u*h*d-c*f*g,this._y=c*f*d+u*h*g,this._z=c*h*g+u*f*d,this._w=c*h*d-u*f*g;break;case"ZYX":this._x=u*h*d-c*f*g,this._y=c*f*d+u*h*g,this._z=c*h*g-u*f*d,this._w=c*h*d+u*f*g;break;case"YZX":this._x=u*h*d+c*f*g,this._y=c*f*d+u*h*g,this._z=c*h*g-u*f*d,this._w=c*h*d-u*f*g;break;case"XZY":this._x=u*h*d-c*f*g,this._y=c*f*d-u*h*g,this._z=c*h*g+u*f*d,this._w=c*h*d+u*f*g;break;default:Ne("Quaternion: .setFromEuler() encountered an unknown order: "+o)}return i===!0&&this._onChangeCallback(),this}setFromAxisAngle(e,i){let n=i/2,s=Math.sin(n);return this._x=e.x*s,this._y=e.y*s,this._z=e.z*s,this._w=Math.cos(n),this._onChangeCallback(),this}setFromRotationMatrix(e){let i=e.elements,n=i[0],s=i[4],r=i[8],o=i[1],a=i[5],l=i[9],c=i[2],h=i[6],d=i[10],u=n+a+d;if(u>0){let f=.5/Math.sqrt(u+1);this._w=.25/f,this._x=(h-l)*f,this._y=(r-c)*f,this._z=(o-s)*f}else if(n>a&&n>d){let f=2*Math.sqrt(1+n-a-d);this._w=(h-l)/f,this._x=.25*f,this._y=(s+o)/f,this._z=(r+c)/f}else if(a>d){let f=2*Math.sqrt(1+a-n-d);this._w=(r-c)/f,this._x=(s+o)/f,this._y=.25*f,this._z=(l+h)/f}else{let f=2*Math.sqrt(1+d-n-a);this._w=(o-s)/f,this._x=(r+c)/f,this._y=(l+h)/f,this._z=.25*f}return this._onChangeCallback(),this}setFromUnitVectors(e,i){let n=e.dot(i)+1;return n<1e-8?(n=0,Math.abs(e.x)>Math.abs(e.z)?(this._x=-e.y,this._y=e.x,this._z=0,this._w=n):(this._x=0,this._y=-e.z,this._z=e.y,this._w=n)):(this._x=e.y*i.z-e.z*i.y,this._y=e.z*i.x-e.x*i.z,this._z=e.x*i.y-e.y*i.x,this._w=n),this.normalize()}angleTo(e){return 2*Math.acos(Math.abs(je(this.dot(e),-1,1)))}rotateTowards(e,i){let n=this.angleTo(e);if(n===0)return this;let s=Math.min(1,i/n);return this.slerp(e,s),this}identity(){return this.set(0,0,0,1)}invert(){return this.conjugate()}conjugate(){return this._x*=-1,this._y*=-1,this._z*=-1,this._onChangeCallback(),this}dot(e){return this._x*e._x+this._y*e._y+this._z*e._z+this._w*e._w}lengthSq(){return this._x*this._x+this._y*this._y+this._z*this._z+this._w*this._w}length(){return Math.sqrt(this._x*this._x+this._y*this._y+this._z*this._z+this._w*this._w)}normalize(){let e=this.length();return e===0?(this._x=0,this._y=0,this._z=0,this._w=1):(e=1/e,this._x=this._x*e,this._y=this._y*e,this._z=this._z*e,this._w=this._w*e),this._onChangeCallback(),this}multiply(e){return this.multiplyQuaternions(this,e)}premultiply(e){return this.multiplyQuaternions(e,this)}multiplyQuaternions(e,i){let n=e._x,s=e._y,r=e._z,o=e._w,a=i._x,l=i._y,c=i._z,h=i._w;return this._x=n*h+o*a+s*c-r*l,this._y=s*h+o*l+r*a-n*c,this._z=r*h+o*c+n*l-s*a,this._w=o*h-n*a-s*l-r*c,this._onChangeCallback(),this}slerp(e,i){let n=e._x,s=e._y,r=e._z,o=e._w,a=this.dot(e);a<0&&(n=-n,s=-s,r=-r,o=-o,a=-a);let l=1-i;if(a<.9995){let c=Math.acos(a),h=Math.sin(c);l=Math.sin(l*c)/h,i=Math.sin(i*c)/h,this._x=this._x*l+n*i,this._y=this._y*l+s*i,this._z=this._z*l+r*i,this._w=this._w*l+o*i,this._onChangeCallback()}else this._x=this._x*l+n*i,this._y=this._y*l+s*i,this._z=this._z*l+r*i,this._w=this._w*l+o*i,this.normalize();return this}slerpQuaternions(e,i,n){return this.copy(e).slerp(i,n)}random(){let e=2*Math.PI*Math.random(),i=2*Math.PI*Math.random(),n=Math.random(),s=Math.sqrt(1-n),r=Math.sqrt(n);return this.set(s*Math.sin(e),s*Math.cos(e),r*Math.sin(i),r*Math.cos(i))}equals(e){return e._x===this._x&&e._y===this._y&&e._z===this._z&&e._w===this._w}fromArray(e,i=0){return this._x=e[i],this._y=e[i+1],this._z=e[i+2],this._w=e[i+3],this._onChangeCallback(),this}toArray(e=[],i=0){return e[i]=this._x,e[i+1]=this._y,e[i+2]=this._z,e[i+3]=this._w,e}fromBufferAttribute(e,i){return this._x=e.getX(i),this._y=e.getY(i),this._z=e.getZ(i),this._w=e.getW(i),this._onChangeCallback(),this}toJSON(){return this.toArray()}_onChange(e){return this._onChangeCallback=e,this}_onChangeCallback(){}*[Symbol.iterator](){yield this._x,yield this._y,yield this._z,yield this._w}},P=class{static{this.prototype.isVector3=!0}constructor(e=0,i=0,n=0){this.x=e,this.y=i,this.z=n}set(e,i,n){return n===void 0&&(n=this.z),this.x=e,this.y=i,this.z=n,this}setScalar(e){return this.x=e,this.y=e,this.z=e,this}setX(e){return this.x=e,this}setY(e){return this.y=e,this}setZ(e){return this.z=e,this}setComponent(e,i){switch(e){case 0:this.x=i;break;case 1:this.y=i;break;case 2:this.z=i;break;default:throw new Error("THREE.Vector3: index is out of range: "+e)}return this}getComponent(e){switch(e){case 0:return this.x;case 1:return this.y;case 2:return this.z;default:throw new Error("THREE.Vector3: index is out of range: "+e)}}clone(){return new this.constructor(this.x,this.y,this.z)}copy(e){return this.x=e.x,this.y=e.y,this.z=e.z,this}add(e){return this.x+=e.x,this.y+=e.y,this.z+=e.z,this}addScalar(e){return this.x+=e,this.y+=e,this.z+=e,this}addVectors(e,i){return this.x=e.x+i.x,this.y=e.y+i.y,this.z=e.z+i.z,this}addScaledVector(e,i){return this.x+=e.x*i,this.y+=e.y*i,this.z+=e.z*i,this}sub(e){return this.x-=e.x,this.y-=e.y,this.z-=e.z,this}subScalar(e){return this.x-=e,this.y-=e,this.z-=e,this}subVectors(e,i){return this.x=e.x-i.x,this.y=e.y-i.y,this.z=e.z-i.z,this}multiply(e){return this.x*=e.x,this.y*=e.y,this.z*=e.z,this}multiplyScalar(e){return this.x*=e,this.y*=e,this.z*=e,this}multiplyVectors(e,i){return this.x=e.x*i.x,this.y=e.y*i.y,this.z=e.z*i.z,this}applyEuler(e){return this.applyQuaternion(Cu.setFromEuler(e))}applyAxisAngle(e,i){return this.applyQuaternion(Cu.setFromAxisAngle(e,i))}applyMatrix3(e){let i=this.x,n=this.y,s=this.z,r=e.elements;return this.x=r[0]*i+r[3]*n+r[6]*s,this.y=r[1]*i+r[4]*n+r[7]*s,this.z=r[2]*i+r[5]*n+r[8]*s,this}applyNormalMatrix(e){return this.applyMatrix3(e).normalize()}applyMatrix4(e){let i=this.x,n=this.y,s=this.z,r=e.elements,o=1/(r[3]*i+r[7]*n+r[11]*s+r[15]);return this.x=(r[0]*i+r[4]*n+r[8]*s+r[12])*o,this.y=(r[1]*i+r[5]*n+r[9]*s+r[13])*o,this.z=(r[2]*i+r[6]*n+r[10]*s+r[14])*o,this}applyQuaternion(e){let i=this.x,n=this.y,s=this.z,r=e.x,o=e.y,a=e.z,l=e.w,c=2*(o*s-a*n),h=2*(a*i-r*s),d=2*(r*n-o*i);return this.x=i+l*c+o*d-a*h,this.y=n+l*h+a*c-r*d,this.z=s+l*d+r*h-o*c,this}project(e){return this.applyMatrix4(e.matrixWorldInverse).applyMatrix4(e.projectionMatrix)}unproject(e){return this.applyMatrix4(e.projectionMatrixInverse).applyMatrix4(e.matrixWorld)}transformDirection(e){let i=this.x,n=this.y,s=this.z,r=e.elements;return this.x=r[0]*i+r[4]*n+r[8]*s,this.y=r[1]*i+r[5]*n+r[9]*s,this.z=r[2]*i+r[6]*n+r[10]*s,this.normalize()}divide(e){return this.x/=e.x,this.y/=e.y,this.z/=e.z,this}divideScalar(e){return this.multiplyScalar(1/e)}min(e){return this.x=Math.min(this.x,e.x),this.y=Math.min(this.y,e.y),this.z=Math.min(this.z,e.z),this}max(e){return this.x=Math.max(this.x,e.x),this.y=Math.max(this.y,e.y),this.z=Math.max(this.z,e.z),this}clamp(e,i){return this.x=je(this.x,e.x,i.x),this.y=je(this.y,e.y,i.y),this.z=je(this.z,e.z,i.z),this}clampScalar(e,i){return this.x=je(this.x,e,i),this.y=je(this.y,e,i),this.z=je(this.z,e,i),this}clampLength(e,i){let n=this.length();return this.divideScalar(n||1).multiplyScalar(je(n,e,i))}floor(){return this.x=Math.floor(this.x),this.y=Math.floor(this.y),this.z=Math.floor(this.z),this}ceil(){return this.x=Math.ceil(this.x),this.y=Math.ceil(this.y),this.z=Math.ceil(this.z),this}round(){return this.x=Math.round(this.x),this.y=Math.round(this.y),this.z=Math.round(this.z),this}roundToZero(){return this.x=Math.trunc(this.x),this.y=Math.trunc(this.y),this.z=Math.trunc(this.z),this}negate(){return this.x=-this.x,this.y=-this.y,this.z=-this.z,this}dot(e){return this.x*e.x+this.y*e.y+this.z*e.z}lengthSq(){return this.x*this.x+this.y*this.y+this.z*this.z}length(){return Math.sqrt(this.x*this.x+this.y*this.y+this.z*this.z)}manhattanLength(){return Math.abs(this.x)+Math.abs(this.y)+Math.abs(this.z)}normalize(){return this.divideScalar(this.length()||1)}setLength(e){return this.normalize().multiplyScalar(e)}lerp(e,i){return this.x+=(e.x-this.x)*i,this.y+=(e.y-this.y)*i,this.z+=(e.z-this.z)*i,this}lerpVectors(e,i,n){return this.x=e.x+(i.x-e.x)*n,this.y=e.y+(i.y-e.y)*n,this.z=e.z+(i.z-e.z)*n,this}cross(e){return this.crossVectors(this,e)}crossVectors(e,i){let n=e.x,s=e.y,r=e.z,o=i.x,a=i.y,l=i.z;return this.x=s*l-r*a,this.y=r*o-n*l,this.z=n*a-s*o,this}projectOnVector(e){let i=e.lengthSq();if(i===0)return this.set(0,0,0);let n=e.dot(this)/i;return this.copy(e).multiplyScalar(n)}projectOnPlane(e){return jl.copy(this).projectOnVector(e),this.sub(jl)}reflect(e){return this.sub(jl.copy(e).multiplyScalar(2*this.dot(e)))}angleTo(e){let i=Math.sqrt(this.lengthSq()*e.lengthSq());if(i===0)return Math.PI/2;let n=this.dot(e)/i;return Math.acos(je(n,-1,1))}distanceTo(e){return Math.sqrt(this.distanceToSquared(e))}distanceToSquared(e){let i=this.x-e.x,n=this.y-e.y,s=this.z-e.z;return i*i+n*n+s*s}manhattanDistanceTo(e){return Math.abs(this.x-e.x)+Math.abs(this.y-e.y)+Math.abs(this.z-e.z)}setFromSpherical(e){return this.setFromSphericalCoords(e.radius,e.phi,e.theta)}setFromSphericalCoords(e,i,n){let s=Math.sin(i)*e;return this.x=s*Math.sin(n),this.y=Math.cos(i)*e,this.z=s*Math.cos(n),this}setFromCylindrical(e){return this.setFromCylindricalCoords(e.radius,e.theta,e.y)}setFromCylindricalCoords(e,i,n){return this.x=e*Math.sin(i),this.y=n,this.z=e*Math.cos(i),this}setFromMatrixPosition(e){let i=e.elements;return this.x=i[12],this.y=i[13],this.z=i[14],this}setFromMatrixScale(e){let i=this.setFromMatrixColumn(e,0).length(),n=this.setFromMatrixColumn(e,1).length(),s=this.setFromMatrixColumn(e,2).length();return this.x=i,this.y=n,this.z=s,this}setFromMatrixColumn(e,i){return this.fromArray(e.elements,i*4)}setFromMatrix3Column(e,i){return this.fromArray(e.elements,i*3)}setFromEuler(e){return this.x=e._x,this.y=e._y,this.z=e._z,this}setFromColor(e){return this.x=e.r,this.y=e.g,this.z=e.b,this}equals(e){return e.x===this.x&&e.y===this.y&&e.z===this.z}fromArray(e,i=0){return this.x=e[i],this.y=e[i+1],this.z=e[i+2],this}toArray(e=[],i=0){return e[i]=this.x,e[i+1]=this.y,e[i+2]=this.z,e}fromBufferAttribute(e,i){return this.x=e.getX(i),this.y=e.getY(i),this.z=e.getZ(i),this}random(){return this.x=Math.random(),this.y=Math.random(),this.z=Math.random(),this}randomDirection(){let e=Math.random()*Math.PI*2,i=Math.random()*2-1,n=Math.sqrt(1-i*i);return this.x=n*Math.cos(e),this.y=i,this.z=n*Math.sin(e),this}*[Symbol.iterator](){yield this.x,yield this.y,yield this.z}},jl=new P,Cu=new vi,Oe=class{static{this.prototype.isMatrix3=!0}constructor(e,i,n,s,r,o,a,l,c){this.elements=[1,0,0,0,1,0,0,0,1],e!==void 0&&this.set(e,i,n,s,r,o,a,l,c)}set(e,i,n,s,r,o,a,l,c){let h=this.elements;return h[0]=e,h[1]=s,h[2]=a,h[3]=i,h[4]=r,h[5]=l,h[6]=n,h[7]=o,h[8]=c,this}identity(){return this.set(1,0,0,0,1,0,0,0,1),this}copy(e){let i=this.elements,n=e.elements;return i[0]=n[0],i[1]=n[1],i[2]=n[2],i[3]=n[3],i[4]=n[4],i[5]=n[5],i[6]=n[6],i[7]=n[7],i[8]=n[8],this}extractBasis(e,i,n){return e.setFromMatrix3Column(this,0),i.setFromMatrix3Column(this,1),n.setFromMatrix3Column(this,2),this}setFromMatrix4(e){let i=e.elements;return this.set(i[0],i[4],i[8],i[1],i[5],i[9],i[2],i[6],i[10]),this}multiply(e){return this.multiplyMatrices(this,e)}premultiply(e){return this.multiplyMatrices(e,this)}multiplyMatrices(e,i){let n=e.elements,s=i.elements,r=this.elements,o=n[0],a=n[3],l=n[6],c=n[1],h=n[4],d=n[7],u=n[2],f=n[5],g=n[8],y=s[0],m=s[3],p=s[6],x=s[1],E=s[4],_=s[7],T=s[2],w=s[5],v=s[8];return r[0]=o*y+a*x+l*T,r[3]=o*m+a*E+l*w,r[6]=o*p+a*_+l*v,r[1]=c*y+h*x+d*T,r[4]=c*m+h*E+d*w,r[7]=c*p+h*_+d*v,r[2]=u*y+f*x+g*T,r[5]=u*m+f*E+g*w,r[8]=u*p+f*_+g*v,this}multiplyScalar(e){let i=this.elements;return i[0]*=e,i[3]*=e,i[6]*=e,i[1]*=e,i[4]*=e,i[7]*=e,i[2]*=e,i[5]*=e,i[8]*=e,this}determinant(){let e=this.elements,i=e[0],n=e[1],s=e[2],r=e[3],o=e[4],a=e[5],l=e[6],c=e[7],h=e[8];return i*o*h-i*a*c-n*r*h+n*a*l+s*r*c-s*o*l}invert(){let e=this.elements,i=e[0],n=e[1],s=e[2],r=e[3],o=e[4],a=e[5],l=e[6],c=e[7],h=e[8],d=h*o-a*c,u=a*l-h*r,f=c*r-o*l,g=i*d+n*u+s*f;if(g===0)return this.set(0,0,0,0,0,0,0,0,0);let y=1/g;return e[0]=d*y,e[1]=(s*c-h*n)*y,e[2]=(a*n-s*o)*y,e[3]=u*y,e[4]=(h*i-s*l)*y,e[5]=(s*r-a*i)*y,e[6]=f*y,e[7]=(n*l-c*i)*y,e[8]=(o*i-n*r)*y,this}transpose(){let e,i=this.elements;return e=i[1],i[1]=i[3],i[3]=e,e=i[2],i[2]=i[6],i[6]=e,e=i[5],i[5]=i[7],i[7]=e,this}getNormalMatrix(e){return this.setFromMatrix4(e).invert().transpose()}transposeIntoArray(e){let i=this.elements;return e[0]=i[0],e[1]=i[3],e[2]=i[6],e[3]=i[1],e[4]=i[4],e[5]=i[7],e[6]=i[2],e[7]=i[5],e[8]=i[8],this}setUvTransform(e,i,n,s,r,o,a){let l=Math.cos(r),c=Math.sin(r);return this.set(n*l,n*c,-n*(l*o+c*a)+o+e,-s*c,s*l,-s*(-c*o+l*a)+a+i,0,0,1),this}scale(e,i){return Lr("Matrix3: .scale() is deprecated. Use .makeScale() instead."),this.premultiply(Kl.makeScale(e,i)),this}rotate(e){return Lr("Matrix3: .rotate() is deprecated. Use .makeRotation() instead."),this.premultiply(Kl.makeRotation(-e)),this}translate(e,i){return Lr("Matrix3: .translate() is deprecated. Use .makeTranslation() instead."),this.premultiply(Kl.makeTranslation(e,i)),this}makeTranslation(e,i){return e.isVector2?this.set(1,0,e.x,0,1,e.y,0,0,1):this.set(1,0,e,0,1,i,0,0,1),this}makeRotation(e){let i=Math.cos(e),n=Math.sin(e);return this.set(i,-n,0,n,i,0,0,0,1),this}makeScale(e,i){return this.set(e,0,0,0,i,0,0,0,1),this}equals(e){let i=this.elements,n=e.elements;for(let s=0;s<9;s++)if(i[s]!==n[s])return!1;return!0}fromArray(e,i=0){for(let n=0;n<9;n++)this.elements[n]=e[n+i];return this}toArray(e=[],i=0){let n=this.elements;return e[i]=n[0],e[i+1]=n[1],e[i+2]=n[2],e[i+3]=n[3],e[i+4]=n[4],e[i+5]=n[5],e[i+6]=n[6],e[i+7]=n[7],e[i+8]=n[8],e}clone(){return new this.constructor().fromArray(this.elements)}},Kl=new Oe,Pu=new Oe().set(.4123908,.3575843,.1804808,.212639,.7151687,.0721923,.0193308,.1191948,.9505322),Iu=new Oe().set(3.2409699,-1.5373832,-.4986108,-.9692436,1.8759675,.0415551,.0556301,-.203977,1.0569715);function D0(){let t={enabled:!0,workingColorSpace:Nr,spaces:{},convert:function(s,r,o){return this.enabled===!1||r===o||!r||!o||(this.spaces[r].transfer===ot&&(s.r=yn(s.r),s.g=yn(s.g),s.b=yn(s.b)),this.spaces[r].primaries!==this.spaces[o].primaries&&(s.applyMatrix3(this.spaces[r].toXYZ),s.applyMatrix3(this.spaces[o].fromXYZ)),this.spaces[o].transfer===ot&&(s.r=qs(s.r),s.g=qs(s.g),s.b=qs(s.b))),s},workingToColorSpace:function(s,r){return this.convert(s,this.workingColorSpace,r)},colorSpaceToWorking:function(s,r){return this.convert(s,r,this.workingColorSpace)},getPrimaries:function(s){return this.spaces[s].primaries},getTransfer:function(s){return s===xi?kr:this.spaces[s].transfer},getToneMappingMode:function(s){return this.spaces[s].outputColorSpaceConfig.toneMappingMode||"standard"},getLuminanceCoefficients:function(s,r=this.workingColorSpace){return s.fromArray(this.spaces[r].luminanceCoefficients)},define:function(s){Object.assign(this.spaces,s)},_getMatrix:function(s,r,o){return s.copy(this.spaces[o].fromXYZ).multiply(this.spaces[r].toXYZ)},_getDrawingBufferColorSpace:function(s){return this.spaces[s].outputColorSpaceConfig.drawingBufferColorSpace},_getUnpackColorSpace:function(s=this.workingColorSpace){return this.spaces[s].workingColorSpaceConfig.unpackColorSpace}},e=[.64,.33,.3,.6,.15,.06],i=[.2126,.7152,.0722],n=[.3127,.329];return t.define({[Nr]:{primaries:e,whitePoint:n,transfer:kr,toXYZ:Pu,fromXYZ:Iu,luminanceCoefficients:i,workingColorSpaceConfig:{unpackColorSpace:mi},outputColorSpaceConfig:{drawingBufferColorSpace:mi}},[mi]:{primaries:e,whitePoint:n,transfer:ot,toXYZ:Pu,fromXYZ:Iu,luminanceCoefficients:i,outputColorSpaceConfig:{drawingBufferColorSpace:mi}}}),t}var Ze=D0();function yn(t){return t<.04045?t*.0773993808:Math.pow(t*.9478672986+.0521327014,2.4)}function qs(t){return t<.0031308?t*12.92:1.055*Math.pow(t,.41666)-.055}var Ds,er=class{static getDataURL(e,i="image/png"){if(/^data:/i.test(e.src)||typeof HTMLCanvasElement>"u")return e.src;let n;if(e instanceof HTMLCanvasElement)n=e;else{Ds===void 0&&(Ds=Fr("canvas")),Ds.width=e.width,Ds.height=e.height;let s=Ds.getContext("2d");e instanceof ImageData?s.putImageData(e,0,0):s.drawImage(e,0,0,e.width,e.height),n=Ds}return n.toDataURL(i)}static sRGBToLinear(e){if(typeof HTMLImageElement<"u"&&e instanceof HTMLImageElement||typeof HTMLCanvasElement<"u"&&e instanceof HTMLCanvasElement||typeof ImageBitmap<"u"&&e instanceof ImageBitmap){let i=Fr("canvas");i.width=e.width,i.height=e.height;let n=i.getContext("2d");n.drawImage(e,0,0,e.width,e.height);let s=n.getImageData(0,0,e.width,e.height),r=s.data;for(let o=0;o<r.length;o++)r[o]=yn(r[o]/255)*255;return n.putImageData(s,0,0),i}else if(e.data){let i=e.data.slice(0);for(let n=0;n<i.length;n++)i instanceof Uint8Array||i instanceof Uint8ClampedArray?i[n]=Math.floor(yn(i[n]/255)*255):i[n]=yn(i[n]);return{data:i,width:e.width,height:e.height}}else return Ne("ImageUtils.sRGBToLinear(): Unsupported image type. No color space conversion applied."),e}},L0=0,_n=class{constructor(e=null){this.isTextureSource=!0,Object.defineProperty(this,"id",{value:L0++}),this.uuid=mr(),this.data=e,this.dataReady=!0,this.version=0}getSize(e){let i=this.data;return typeof HTMLVideoElement<"u"&&i instanceof HTMLVideoElement?e.set(i.videoWidth,i.videoHeight,0):typeof VideoFrame<"u"&&i instanceof VideoFrame?e.set(i.displayWidth,i.displayHeight,0):i!==null?e.set(i.width||0,i.height||0,i.depth||0):e.set(0,0,0),e}set needsUpdate(e){e===!0&&this.version++}toJSON(e){let i=e===void 0||typeof e=="string";if(!i&&e.images[this.uuid]!==void 0)return e.images[this.uuid];let n={uuid:this.uuid,url:""},s=this.data;if(s!==null){let r;if(Array.isArray(s)){r=[];for(let o=0,a=s.length;o<a;o++)s[o].isDataTexture?r.push($l(s[o].image)):r.push($l(s[o]))}else r=$l(s);n.url=r}return i||(e.images[this.uuid]=n),n}};function $l(t){return typeof HTMLImageElement<"u"&&t instanceof HTMLImageElement||typeof HTMLCanvasElement<"u"&&t instanceof HTMLCanvasElement||typeof ImageBitmap<"u"&&t instanceof ImageBitmap?er.getDataURL(t):t.data?{data:Array.from(t.data),width:t.width,height:t.height,type:t.data.constructor.name}:(Ne("Texture: Unable to serialize Texture."),{})}var U0=0,Jl=new P,Zt=class t extends Zi{constructor(e=t.DEFAULT_IMAGE,i=t.DEFAULT_MAPPING,n=Ti,s=Ti,r=Mt,o=yi,a=ki,l=li,c=t.DEFAULT_ANISOTROPY,h=xi){super(),this.isTexture=!0,Object.defineProperty(this,"id",{value:U0++}),this.uuid=mr(),this.name="",this.source=new _n(e),this.mipmaps=[],this.mapping=i,this.channel=0,this.wrapS=n,this.wrapT=s,this.magFilter=r,this.minFilter=o,this.anisotropy=c,this.format=a,this.internalFormat=null,this.type=l,this.offset=new oe(0,0),this.repeat=new oe(1,1),this.center=new oe(0,0),this.rotation=0,this.matrixAutoUpdate=!0,this.matrix=new Oe,this.generateMipmaps=!0,this.mipmapsAutoUpdate=!0,this.premultiplyAlpha=!1,this.flipY=!0,this.unpackAlignment=4,this.colorSpace=h,this.userData={},this.updateRanges=[],this.version=0,this.onUpdate=null,this.renderTarget=null,this.isRenderTargetTexture=!1,this.isArrayTexture=!!(e&&e.depth&&e.depth>1),this.pmremVersion=0,this.isPMREMTexture=!1,this.normalized=!1}get width(){return this.source.getSize(Jl).x}get height(){return this.source.getSize(Jl).y}get depth(){return this.source.getSize(Jl).z}get image(){return this.source.data}set image(e){this.source.data=e}updateMatrix(){this.matrix.setUvTransform(this.offset.x,this.offset.y,this.repeat.x,this.repeat.y,this.rotation,this.center.x,this.center.y)}addUpdateRange(e,i){this.updateRanges.push({start:e,count:i})}clearUpdateRanges(){this.updateRanges.length=0}clone(){return new this.constructor().copy(this)}copy(e){return this.name=e.name,this.source=e.source,this.mipmaps=e.mipmaps.slice(0),this.mapping=e.mapping,this.channel=e.channel,this.wrapS=e.wrapS,this.wrapT=e.wrapT,this.magFilter=e.magFilter,this.minFilter=e.minFilter,this.anisotropy=e.anisotropy,this.format=e.format,this.internalFormat=e.internalFormat,this.type=e.type,this.normalized=e.normalized,this.offset.copy(e.offset),this.repeat.copy(e.repeat),this.center.copy(e.center),this.rotation=e.rotation,this.matrixAutoUpdate=e.matrixAutoUpdate,this.matrix.copy(e.matrix),this.generateMipmaps=e.generateMipmaps,this.mipmapsAutoUpdate=e.mipmapsAutoUpdate,this.premultiplyAlpha=e.premultiplyAlpha,this.flipY=e.flipY,this.unpackAlignment=e.unpackAlignment,this.colorSpace=e.colorSpace,this.renderTarget=e.renderTarget,this.isRenderTargetTexture=e.isRenderTargetTexture,this.isPMREMTexture=e.isPMREMTexture,this.isArrayTexture=e.isArrayTexture,this.userData=JSON.parse(JSON.stringify(e.userData)),this.needsUpdate=!0,this}setValues(e){for(let i in e){let n=e[i];if(n===void 0){Ne(`Texture.setValues(): parameter '${i}' has value of undefined.`);continue}let s=this[i];if(s===void 0){Ne(`Texture.setValues(): property '${i}' does not exist.`);continue}s&&n&&s.isVector2&&n.isVector2||s&&n&&s.isVector3&&n.isVector3||s&&n&&s.isMatrix3&&n.isMatrix3?s.copy(n):this[i]=n}}toJSON(e){let i=e===void 0||typeof e=="string";if(!i&&e.textures[this.uuid]!==void 0)return e.textures[this.uuid];let n={metadata:{version:4.7,type:"Texture",generator:"Texture.toJSON"},uuid:this.uuid,name:this.name,image:this.source.toJSON(e).uuid,mapping:this.mapping,channel:this.channel,repeat:[this.repeat.x,this.repeat.y],offset:[this.offset.x,this.offset.y],center:[this.center.x,this.center.y],rotation:this.rotation,wrap:[this.wrapS,this.wrapT],format:this.format,internalFormat:this.internalFormat,type:this.type,normalized:this.normalized,colorSpace:this.colorSpace,minFilter:this.minFilter,magFilter:this.magFilter,anisotropy:this.anisotropy,flipY:this.flipY,generateMipmaps:this.generateMipmaps,mipmapsAutoUpdate:this.mipmapsAutoUpdate,premultiplyAlpha:this.premultiplyAlpha,unpackAlignment:this.unpackAlignment};return Object.keys(this.userData).length>0&&(n.userData=this.userData),i||(e.textures[this.uuid]=n),n}dispose(){this.dispatchEvent({type:"dispose"})}transformUv(e){if(this.mapping!==Lc)return e;if(e.applyMatrix3(this.matrix),e.x<0||e.x>1)switch(this.wrapS){case Zs:e.x=e.x-Math.floor(e.x);break;case Ti:e.x=e.x<0?0:1;break;case js:Math.abs(Math.floor(e.x)%2)===1?e.x=Math.ceil(e.x)-e.x:e.x=e.x-Math.floor(e.x);break}if(e.y<0||e.y>1)switch(this.wrapT){case Zs:e.y=e.y-Math.floor(e.y);break;case Ti:e.y=e.y<0?0:1;break;case js:Math.abs(Math.floor(e.y)%2)===1?e.y=Math.ceil(e.y)-e.y:e.y=e.y-Math.floor(e.y);break}return this.flipY&&(e.y=1-e.y),e}set needsUpdate(e){e===!0&&(this.version++,this.source.needsUpdate=!0)}set needsPMREMUpdate(e){e===!0&&this.pmremVersion++}};Zt.DEFAULT_IMAGE=null;Zt.DEFAULT_MAPPING=Lc;Zt.DEFAULT_ANISOTROPY=1;var yt=class{static{this.prototype.isVector4=!0}constructor(e=0,i=0,n=0,s=1){this.x=e,this.y=i,this.z=n,this.w=s}get width(){return this.z}set width(e){this.z=e}get height(){return this.w}set height(e){this.w=e}set(e,i,n,s){return this.x=e,this.y=i,this.z=n,this.w=s,this}setScalar(e){return this.x=e,this.y=e,this.z=e,this.w=e,this}setX(e){return this.x=e,this}setY(e){return this.y=e,this}setZ(e){return this.z=e,this}setW(e){return this.w=e,this}setComponent(e,i){switch(e){case 0:this.x=i;break;case 1:this.y=i;break;case 2:this.z=i;break;case 3:this.w=i;break;default:throw new Error("THREE.Vector4: index is out of range: "+e)}return this}getComponent(e){switch(e){case 0:return this.x;case 1:return this.y;case 2:return this.z;case 3:return this.w;default:throw new Error("THREE.Vector4: index is out of range: "+e)}}clone(){return new this.constructor(this.x,this.y,this.z,this.w)}copy(e){return this.x=e.x,this.y=e.y,this.z=e.z,this.w=e.w!==void 0?e.w:1,this}add(e){return this.x+=e.x,this.y+=e.y,this.z+=e.z,this.w+=e.w,this}addScalar(e){return this.x+=e,this.y+=e,this.z+=e,this.w+=e,this}addVectors(e,i){return this.x=e.x+i.x,this.y=e.y+i.y,this.z=e.z+i.z,this.w=e.w+i.w,this}addScaledVector(e,i){return this.x+=e.x*i,this.y+=e.y*i,this.z+=e.z*i,this.w+=e.w*i,this}sub(e){return this.x-=e.x,this.y-=e.y,this.z-=e.z,this.w-=e.w,this}subScalar(e){return this.x-=e,this.y-=e,this.z-=e,this.w-=e,this}subVectors(e,i){return this.x=e.x-i.x,this.y=e.y-i.y,this.z=e.z-i.z,this.w=e.w-i.w,this}multiply(e){return this.x*=e.x,this.y*=e.y,this.z*=e.z,this.w*=e.w,this}multiplyScalar(e){return this.x*=e,this.y*=e,this.z*=e,this.w*=e,this}applyMatrix4(e){let i=this.x,n=this.y,s=this.z,r=this.w,o=e.elements;return this.x=o[0]*i+o[4]*n+o[8]*s+o[12]*r,this.y=o[1]*i+o[5]*n+o[9]*s+o[13]*r,this.z=o[2]*i+o[6]*n+o[10]*s+o[14]*r,this.w=o[3]*i+o[7]*n+o[11]*s+o[15]*r,this}divide(e){return this.x/=e.x,this.y/=e.y,this.z/=e.z,this.w/=e.w,this}divideScalar(e){return this.multiplyScalar(1/e)}setAxisAngleFromQuaternion(e){this.w=2*Math.acos(e.w);let i=Math.sqrt(1-e.w*e.w);return i<1e-4?(this.x=1,this.y=0,this.z=0):(this.x=e.x/i,this.y=e.y/i,this.z=e.z/i),this}setAxisAngleFromRotationMatrix(e){let i,n,s,r,l=e.elements,c=l[0],h=l[4],d=l[8],u=l[1],f=l[5],g=l[9],y=l[2],m=l[6],p=l[10];if(Math.abs(h-u)<.01&&Math.abs(d-y)<.01&&Math.abs(g-m)<.01){if(Math.abs(h+u)<.1&&Math.abs(d+y)<.1&&Math.abs(g+m)<.1&&Math.abs(c+f+p-3)<.1)return this.set(1,0,0,0),this;i=Math.PI;let E=(c+1)/2,_=(f+1)/2,T=(p+1)/2,w=(h+u)/4,v=(d+y)/4,S=(g+m)/4;return E>_&&E>T?E<.01?(n=0,s=.707106781,r=.707106781):(n=Math.sqrt(E),s=w/n,r=v/n):_>T?_<.01?(n=.707106781,s=0,r=.707106781):(s=Math.sqrt(_),n=w/s,r=S/s):T<.01?(n=.707106781,s=.707106781,r=0):(r=Math.sqrt(T),n=v/r,s=S/r),this.set(n,s,r,i),this}let x=Math.sqrt((m-g)*(m-g)+(d-y)*(d-y)+(u-h)*(u-h));return Math.abs(x)<.001&&(x=1),this.x=(m-g)/x,this.y=(d-y)/x,this.z=(u-h)/x,this.w=Math.acos((c+f+p-1)/2),this}setFromMatrixPosition(e){let i=e.elements;return this.x=i[12],this.y=i[13],this.z=i[14],this.w=i[15],this}min(e){return this.x=Math.min(this.x,e.x),this.y=Math.min(this.y,e.y),this.z=Math.min(this.z,e.z),this.w=Math.min(this.w,e.w),this}max(e){return this.x=Math.max(this.x,e.x),this.y=Math.max(this.y,e.y),this.z=Math.max(this.z,e.z),this.w=Math.max(this.w,e.w),this}clamp(e,i){return this.x=je(this.x,e.x,i.x),this.y=je(this.y,e.y,i.y),this.z=je(this.z,e.z,i.z),this.w=je(this.w,e.w,i.w),this}clampScalar(e,i){return this.x=je(this.x,e,i),this.y=je(this.y,e,i),this.z=je(this.z,e,i),this.w=je(this.w,e,i),this}clampLength(e,i){let n=this.length();return this.divideScalar(n||1).multiplyScalar(je(n,e,i))}floor(){return this.x=Math.floor(this.x),this.y=Math.floor(this.y),this.z=Math.floor(this.z),this.w=Math.floor(this.w),this}ceil(){return this.x=Math.ceil(this.x),this.y=Math.ceil(this.y),this.z=Math.ceil(this.z),this.w=Math.ceil(this.w),this}round(){return this.x=Math.round(this.x),this.y=Math.round(this.y),this.z=Math.round(this.z),this.w=Math.round(this.w),this}roundToZero(){return this.x=Math.trunc(this.x),this.y=Math.trunc(this.y),this.z=Math.trunc(this.z),this.w=Math.trunc(this.w),this}negate(){return this.x=-this.x,this.y=-this.y,this.z=-this.z,this.w=-this.w,this}dot(e){return this.x*e.x+this.y*e.y+this.z*e.z+this.w*e.w}lengthSq(){return this.x*this.x+this.y*this.y+this.z*this.z+this.w*this.w}length(){return Math.sqrt(this.x*this.x+this.y*this.y+this.z*this.z+this.w*this.w)}manhattanLength(){return Math.abs(this.x)+Math.abs(this.y)+Math.abs(this.z)+Math.abs(this.w)}normalize(){return this.divideScalar(this.length()||1)}setLength(e){return this.normalize().multiplyScalar(e)}lerp(e,i){return this.x+=(e.x-this.x)*i,this.y+=(e.y-this.y)*i,this.z+=(e.z-this.z)*i,this.w+=(e.w-this.w)*i,this}lerpVectors(e,i,n){return this.x=e.x+(i.x-e.x)*n,this.y=e.y+(i.y-e.y)*n,this.z=e.z+(i.z-e.z)*n,this.w=e.w+(i.w-e.w)*n,this}equals(e){return e.x===this.x&&e.y===this.y&&e.z===this.z&&e.w===this.w}fromArray(e,i=0){return this.x=e[i],this.y=e[i+1],this.z=e[i+2],this.w=e[i+3],this}toArray(e=[],i=0){return e[i]=this.x,e[i+1]=this.y,e[i+2]=this.z,e[i+3]=this.w,e}fromBufferAttribute(e,i){return this.x=e.getX(i),this.y=e.getY(i),this.z=e.getZ(i),this.w=e.getW(i),this}random(){return this.x=Math.random(),this.y=Math.random(),this.z=Math.random(),this.w=Math.random(),this}*[Symbol.iterator](){yield this.x,yield this.y,yield this.z,yield this.w}},fa=class extends Zi{constructor(e=1,i=1,n={}){super(),n=Object.assign({generateMipmaps:!1,internalFormat:null,minFilter:Mt,depthBuffer:!0,stencilBuffer:!1,resolveColorBuffer:!0,resolveDepthBuffer:!0,resolveStencilBuffer:!0,storeMultisampledColorBuffer:!0,storeMultisampledDepthBuffer:!0,storeMultisampledStencilBuffer:!0,depthTexture:null,samples:0,count:1,depth:1,multiview:!1,useArrayDepthTexture:!1},n),this.isRenderTarget=!0,this.width=e,this.height=i,this.depth=n.depth,this.scissor=new yt(0,0,e,i),this.scissorTest=!1,this.viewport=new yt(0,0,e,i),this.textures=[];let s=n.count;for(let r=0;r<s;r++)this.textures[r]=new Zt({width:e,height:i,depth:n.depth}),this.textures[r].isRenderTargetTexture=!0,this.textures[r].renderTarget=this;this._setTextureOptions(n),this.depthBuffer=n.depthBuffer,this.stencilBuffer=n.stencilBuffer,this.resolveColorBuffer=n.resolveColorBuffer,this.resolveDepthBuffer=n.resolveDepthBuffer,this.resolveStencilBuffer=n.resolveStencilBuffer,this.storeMultisampledColorBuffer=n.storeMultisampledColorBuffer,this.storeMultisampledDepthBuffer=n.storeMultisampledDepthBuffer,this.storeMultisampledStencilBuffer=n.storeMultisampledStencilBuffer,this._depthTexture=null,this.depthTexture=n.depthTexture,this.samples=n.samples,this.multiview=n.multiview,this.useArrayDepthTexture=n.useArrayDepthTexture}_setTextureOptions(e={}){let i={minFilter:Mt,generateMipmaps:!1,flipY:!1,internalFormat:null};e.mapping!==void 0&&(i.mapping=e.mapping),e.wrapS!==void 0&&(i.wrapS=e.wrapS),e.wrapT!==void 0&&(i.wrapT=e.wrapT),e.wrapR!==void 0&&(i.wrapR=e.wrapR),e.magFilter!==void 0&&(i.magFilter=e.magFilter),e.minFilter!==void 0&&(i.minFilter=e.minFilter),e.format!==void 0&&(i.format=e.format),e.type!==void 0&&(i.type=e.type),e.anisotropy!==void 0&&(i.anisotropy=e.anisotropy),e.colorSpace!==void 0&&(i.colorSpace=e.colorSpace),e.flipY!==void 0&&(i.flipY=e.flipY),e.generateMipmaps!==void 0&&(i.generateMipmaps=e.generateMipmaps),e.mipmapsAutoUpdate!==void 0&&(i.mipmapsAutoUpdate=e.mipmapsAutoUpdate),e.internalFormat!==void 0&&(i.internalFormat=e.internalFormat);for(let n=0;n<this.textures.length;n++)this.textures[n].setValues(i)}get texture(){return this.textures[0]}set texture(e){this.textures[0]=e}set depthTexture(e){this._depthTexture!==null&&this._depthTexture.renderTarget===this&&(this._depthTexture.renderTarget=null),e!==null&&e.renderTarget===null&&(e.renderTarget=this),this._depthTexture=e}get depthTexture(){return this._depthTexture}setSize(e,i,n=1){if(this.width!==e||this.height!==i||this.depth!==n){this.width=e,this.height=i,this.depth=n;for(let s=0,r=this.textures.length;s<r;s++)this.textures[s].image.width=e,this.textures[s].image.height=i,this.textures[s].image.depth=n,this.textures[s].isData3DTexture!==!0&&(this.textures[s].isArrayTexture=this.textures[s].image.depth>1);this.dispose()}this.viewport.set(0,0,e,i),this.scissor.set(0,0,e,i)}clone(){return new this.constructor().copy(this)}copy(e){this.width=e.width,this.height=e.height,this.depth=e.depth,this.scissor.copy(e.scissor),this.scissorTest=e.scissorTest,this.viewport.copy(e.viewport),this.textures.length=0;for(let i=0,n=e.textures.length;i<n;i++){this.textures[i]=e.textures[i].clone(),this.textures[i].isRenderTargetTexture=!0,this.textures[i].renderTarget=this;let s=Object.assign({},e.textures[i].image);this.textures[i].source=new _n(s)}if(this.depthBuffer=e.depthBuffer,this.stencilBuffer=e.stencilBuffer,this.resolveColorBuffer=e.resolveColorBuffer,this.resolveDepthBuffer=e.resolveDepthBuffer,this.resolveStencilBuffer=e.resolveStencilBuffer,this.storeMultisampledColorBuffer=e.storeMultisampledColorBuffer,this.storeMultisampledDepthBuffer=e.storeMultisampledDepthBuffer,this.storeMultisampledStencilBuffer=e.storeMultisampledStencilBuffer,e.depthTexture!==null)if(e.depthTexture.renderTarget===e){let i=e.depthTexture.clone();i.renderTarget=null,this.depthTexture=i}else this.depthTexture=e.depthTexture;else this.depthTexture=null;return this.samples=e.samples,this.multiview=e.multiview,this.useArrayDepthTexture=e.useArrayDepthTexture,this}dispose(){this.dispatchEvent({type:"dispose"})}},Rt=class extends fa{constructor(e=1,i=1,n={}){super(e,i,n),this.isWebGLRenderTarget=!0}},zr=class extends Zt{constructor(e=null,i=1,n=1,s=1){super(null),this.isDataArrayTexture=!0,this.image={data:e,width:i,height:n,depth:s},this.magFilter=Nt,this.minFilter=Nt,this.wrapR=Ti,this.generateMipmaps=!1,this.flipY=!1,this.unpackAlignment=1,this.layerUpdates=new Set}copy(e){return super.copy(e),this.wrapR=e.wrapR,this}addLayerUpdate(e){this.layerUpdates.add(e)}clearLayerUpdates(){this.layerUpdates.clear()}};var pa=class extends Zt{constructor(e=null,i=1,n=1,s=1){super(null),this.isData3DTexture=!0,this.image={data:e,width:i,height:n,depth:s},this.magFilter=Nt,this.minFilter=Nt,this.wrapR=Ti,this.generateMipmaps=!1,this.flipY=!1,this.unpackAlignment=1}copy(e){return super.copy(e),this.wrapR=e.wrapR,this}};var at=class t{static{this.prototype.isMatrix4=!0}constructor(e,i,n,s,r,o,a,l,c,h,d,u,f,g,y,m){this.elements=[1,0,0,0,0,1,0,0,0,0,1,0,0,0,0,1],e!==void 0&&this.set(e,i,n,s,r,o,a,l,c,h,d,u,f,g,y,m)}set(e,i,n,s,r,o,a,l,c,h,d,u,f,g,y,m){let p=this.elements;return p[0]=e,p[4]=i,p[8]=n,p[12]=s,p[1]=r,p[5]=o,p[9]=a,p[13]=l,p[2]=c,p[6]=h,p[10]=d,p[14]=u,p[3]=f,p[7]=g,p[11]=y,p[15]=m,this}identity(){return this.set(1,0,0,0,0,1,0,0,0,0,1,0,0,0,0,1),this}clone(){return new t().fromArray(this.elements)}copy(e){let i=this.elements,n=e.elements;return i[0]=n[0],i[1]=n[1],i[2]=n[2],i[3]=n[3],i[4]=n[4],i[5]=n[5],i[6]=n[6],i[7]=n[7],i[8]=n[8],i[9]=n[9],i[10]=n[10],i[11]=n[11],i[12]=n[12],i[13]=n[13],i[14]=n[14],i[15]=n[15],this}copyPosition(e){let i=this.elements,n=e.elements;return i[12]=n[12],i[13]=n[13],i[14]=n[14],this}setFromMatrix3(e){let i=e.elements;return this.set(i[0],i[3],i[6],0,i[1],i[4],i[7],0,i[2],i[5],i[8],0,0,0,0,1),this}extractBasis(e,i,n){return this.determinantAffine()===0?(e.set(1,0,0),i.set(0,1,0),n.set(0,0,1),this):(e.setFromMatrixColumn(this,0),i.setFromMatrixColumn(this,1),n.setFromMatrixColumn(this,2),this)}makeBasis(e,i,n){return this.set(e.x,i.x,n.x,0,e.y,i.y,n.y,0,e.z,i.z,n.z,0,0,0,0,1),this}extractRotation(e){if(e.determinantAffine()===0)return this.identity();let i=this.elements,n=e.elements,s=1/Ls.setFromMatrixColumn(e,0).length(),r=1/Ls.setFromMatrixColumn(e,1).length(),o=1/Ls.setFromMatrixColumn(e,2).length();return i[0]=n[0]*s,i[1]=n[1]*s,i[2]=n[2]*s,i[3]=0,i[4]=n[4]*r,i[5]=n[5]*r,i[6]=n[6]*r,i[7]=0,i[8]=n[8]*o,i[9]=n[9]*o,i[10]=n[10]*o,i[11]=0,i[12]=0,i[13]=0,i[14]=0,i[15]=1,this}makeRotationFromEuler(e){let i=this.elements,n=e.x,s=e.y,r=e.z,o=Math.cos(n),a=Math.sin(n),l=Math.cos(s),c=Math.sin(s),h=Math.cos(r),d=Math.sin(r);if(e.order==="XYZ"){let u=o*h,f=o*d,g=a*h,y=a*d;i[0]=l*h,i[4]=-l*d,i[8]=c,i[1]=f+g*c,i[5]=u-y*c,i[9]=-a*l,i[2]=y-u*c,i[6]=g+f*c,i[10]=o*l}else if(e.order==="YXZ"){let u=l*h,f=l*d,g=c*h,y=c*d;i[0]=u+y*a,i[4]=g*a-f,i[8]=o*c,i[1]=o*d,i[5]=o*h,i[9]=-a,i[2]=f*a-g,i[6]=y+u*a,i[10]=o*l}else if(e.order==="ZXY"){let u=l*h,f=l*d,g=c*h,y=c*d;i[0]=u-y*a,i[4]=-o*d,i[8]=g+f*a,i[1]=f+g*a,i[5]=o*h,i[9]=y-u*a,i[2]=-o*c,i[6]=a,i[10]=o*l}else if(e.order==="ZYX"){let u=o*h,f=o*d,g=a*h,y=a*d;i[0]=l*h,i[4]=g*c-f,i[8]=u*c+y,i[1]=l*d,i[5]=y*c+u,i[9]=f*c-g,i[2]=-c,i[6]=a*l,i[10]=o*l}else if(e.order==="YZX"){let u=o*l,f=o*c,g=a*l,y=a*c;i[0]=l*h,i[4]=y-u*d,i[8]=g*d+f,i[1]=d,i[5]=o*h,i[9]=-a*h,i[2]=-c*h,i[6]=f*d+g,i[10]=u-y*d}else if(e.order==="XZY"){let u=o*l,f=o*c,g=a*l,y=a*c;i[0]=l*h,i[4]=-d,i[8]=c*h,i[1]=u*d+y,i[5]=o*h,i[9]=f*d-g,i[2]=g*d-f,i[6]=a*h,i[10]=y*d+u}return i[3]=0,i[7]=0,i[11]=0,i[12]=0,i[13]=0,i[14]=0,i[15]=1,this}makeRotationFromQuaternion(e){return this.compose(N0,e,k0)}lookAt(e,i,n){let s=this.elements;return Di.subVectors(e,i),Di.lengthSq()===0&&(Di.z=1),Di.normalize(),Nn.crossVectors(n,Di),Nn.lengthSq()===0&&(Math.abs(n.z)===1?Di.x+=1e-4:Di.z+=1e-4,Di.normalize(),Nn.crossVectors(n,Di)),Nn.normalize(),Do.crossVectors(Di,Nn),s[0]=Nn.x,s[4]=Do.x,s[8]=Di.x,s[1]=Nn.y,s[5]=Do.y,s[9]=Di.y,s[2]=Nn.z,s[6]=Do.z,s[10]=Di.z,this}multiply(e){return this.multiplyMatrices(this,e)}premultiply(e){return this.multiplyMatrices(e,this)}multiplyMatrices(e,i){let n=e.elements,s=i.elements,r=this.elements,o=n[0],a=n[4],l=n[8],c=n[12],h=n[1],d=n[5],u=n[9],f=n[13],g=n[2],y=n[6],m=n[10],p=n[14],x=n[3],E=n[7],_=n[11],T=n[15],w=s[0],v=s[4],S=s[8],I=s[12],C=s[1],U=s[5],k=s[9],O=s[13],R=s[2],F=s[6],X=s[10],H=s[14],te=s[3],q=s[7],J=s[11],ie=s[15];return r[0]=o*w+a*C+l*R+c*te,r[4]=o*v+a*U+l*F+c*q,r[8]=o*S+a*k+l*X+c*J,r[12]=o*I+a*O+l*H+c*ie,r[1]=h*w+d*C+u*R+f*te,r[5]=h*v+d*U+u*F+f*q,r[9]=h*S+d*k+u*X+f*J,r[13]=h*I+d*O+u*H+f*ie,r[2]=g*w+y*C+m*R+p*te,r[6]=g*v+y*U+m*F+p*q,r[10]=g*S+y*k+m*X+p*J,r[14]=g*I+y*O+m*H+p*ie,r[3]=x*w+E*C+_*R+T*te,r[7]=x*v+E*U+_*F+T*q,r[11]=x*S+E*k+_*X+T*J,r[15]=x*I+E*O+_*H+T*ie,this}multiplyScalar(e){let i=this.elements;return i[0]*=e,i[4]*=e,i[8]*=e,i[12]*=e,i[1]*=e,i[5]*=e,i[9]*=e,i[13]*=e,i[2]*=e,i[6]*=e,i[10]*=e,i[14]*=e,i[3]*=e,i[7]*=e,i[11]*=e,i[15]*=e,this}determinant(){let e=this.elements,i=e[0],n=e[4],s=e[8],r=e[12],o=e[1],a=e[5],l=e[9],c=e[13],h=e[2],d=e[6],u=e[10],f=e[14],g=e[3],y=e[7],m=e[11],p=e[15],x=l*f-c*u,E=a*f-c*d,_=a*u-l*d,T=o*f-c*h,w=o*u-l*h,v=o*d-a*h;return i*(y*x-m*E+p*_)-n*(g*x-m*T+p*w)+s*(g*E-y*T+p*v)-r*(g*_-y*w+m*v)}determinantAffine(){let e=this.elements,i=e[0],n=e[4],s=e[8],r=e[1],o=e[5],a=e[9],l=e[2],c=e[6],h=e[10];return i*(o*h-a*c)-n*(r*h-a*l)+s*(r*c-o*l)}transpose(){let e=this.elements,i;return i=e[1],e[1]=e[4],e[4]=i,i=e[2],e[2]=e[8],e[8]=i,i=e[6],e[6]=e[9],e[9]=i,i=e[3],e[3]=e[12],e[12]=i,i=e[7],e[7]=e[13],e[13]=i,i=e[11],e[11]=e[14],e[14]=i,this}setPosition(e,i,n){let s=this.elements;return e.isVector3?(s[12]=e.x,s[13]=e.y,s[14]=e.z):(s[12]=e,s[13]=i,s[14]=n),this}invert(){let e=this.elements,i=e[0],n=e[1],s=e[2],r=e[3],o=e[4],a=e[5],l=e[6],c=e[7],h=e[8],d=e[9],u=e[10],f=e[11],g=e[12],y=e[13],m=e[14],p=e[15],x=i*a-n*o,E=i*l-s*o,_=i*c-r*o,T=n*l-s*a,w=n*c-r*a,v=s*c-r*l,S=h*y-d*g,I=h*m-u*g,C=h*p-f*g,U=d*m-u*y,k=d*p-f*y,O=u*p-f*m,R=x*O-E*k+_*U+T*C-w*I+v*S;if(R===0)return this.set(0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0);let F=1/R;return e[0]=(a*O-l*k+c*U)*F,e[1]=(s*k-n*O-r*U)*F,e[2]=(y*v-m*w+p*T)*F,e[3]=(u*w-d*v-f*T)*F,e[4]=(l*C-o*O-c*I)*F,e[5]=(i*O-s*C+r*I)*F,e[6]=(m*_-g*v-p*E)*F,e[7]=(h*v-u*_+f*E)*F,e[8]=(o*k-a*C+c*S)*F,e[9]=(n*C-i*k-r*S)*F,e[10]=(g*w-y*_+p*x)*F,e[11]=(d*_-h*w-f*x)*F,e[12]=(a*I-o*U-l*S)*F,e[13]=(i*U-n*I+s*S)*F,e[14]=(y*E-g*T-m*x)*F,e[15]=(h*T-d*E+u*x)*F,this}scale(e){let i=this.elements,n=e.x,s=e.y,r=e.z;return i[0]*=n,i[4]*=s,i[8]*=r,i[1]*=n,i[5]*=s,i[9]*=r,i[2]*=n,i[6]*=s,i[10]*=r,i[3]*=n,i[7]*=s,i[11]*=r,this}getMaxScaleOnAxis(){let e=this.elements,i=e[0]*e[0]+e[1]*e[1]+e[2]*e[2],n=e[4]*e[4]+e[5]*e[5]+e[6]*e[6],s=e[8]*e[8]+e[9]*e[9]+e[10]*e[10];return Math.sqrt(Math.max(i,n,s))}makeTranslation(e,i,n){return e.isVector3?this.set(1,0,0,e.x,0,1,0,e.y,0,0,1,e.z,0,0,0,1):this.set(1,0,0,e,0,1,0,i,0,0,1,n,0,0,0,1),this}makeRotationX(e){let i=Math.cos(e),n=Math.sin(e);return this.set(1,0,0,0,0,i,-n,0,0,n,i,0,0,0,0,1),this}makeRotationY(e){let i=Math.cos(e),n=Math.sin(e);return this.set(i,0,n,0,0,1,0,0,-n,0,i,0,0,0,0,1),this}makeRotationZ(e){let i=Math.cos(e),n=Math.sin(e);return this.set(i,-n,0,0,n,i,0,0,0,0,1,0,0,0,0,1),this}makeRotationAxis(e,i){let n=Math.cos(i),s=Math.sin(i),r=1-n,o=e.x,a=e.y,l=e.z,c=r*o,h=r*a;return this.set(c*o+n,c*a-s*l,c*l+s*a,0,c*a+s*l,h*a+n,h*l-s*o,0,c*l-s*a,h*l+s*o,r*l*l+n,0,0,0,0,1),this}makeScale(e,i,n){return this.set(e,0,0,0,0,i,0,0,0,0,n,0,0,0,0,1),this}makeShear(e,i,n,s,r,o){return this.set(1,n,r,0,e,1,o,0,i,s,1,0,0,0,0,1),this}compose(e,i,n){let s=this.elements,r=i._x,o=i._y,a=i._z,l=i._w,c=r+r,h=o+o,d=a+a,u=r*c,f=r*h,g=r*d,y=o*h,m=o*d,p=a*d,x=l*c,E=l*h,_=l*d,T=n.x,w=n.y,v=n.z;return s[0]=(1-(y+p))*T,s[1]=(f+_)*T,s[2]=(g-E)*T,s[3]=0,s[4]=(f-_)*w,s[5]=(1-(u+p))*w,s[6]=(m+x)*w,s[7]=0,s[8]=(g+E)*v,s[9]=(m-x)*v,s[10]=(1-(u+y))*v,s[11]=0,s[12]=e.x,s[13]=e.y,s[14]=e.z,s[15]=1,this}decompose(e,i,n){let s=this.elements;e.x=s[12],e.y=s[13],e.z=s[14];let r=this.determinantAffine();if(r===0)return n.set(1,1,1),i.identity(),this;let o=Ls.set(s[0],s[1],s[2]).length(),a=Ls.set(s[4],s[5],s[6]).length(),l=Ls.set(s[8],s[9],s[10]).length();r<0&&(o=-o),Xi.copy(this);let c=1/o,h=1/a,d=1/l;return Xi.elements[0]*=c,Xi.elements[1]*=c,Xi.elements[2]*=c,Xi.elements[4]*=h,Xi.elements[5]*=h,Xi.elements[6]*=h,Xi.elements[8]*=d,Xi.elements[9]*=d,Xi.elements[10]*=d,i.setFromRotationMatrix(Xi),n.x=o,n.y=a,n.z=l,this}makePerspective(e,i,n,s,r,o,a=Vi,l=!1){let c=this.elements,h=2*r/(i-e),d=2*r/(n-s),u=(i+e)/(i-e),f=(n+s)/(n-s),g,y;if(l)g=r/(o-r),y=o*r/(o-r);else if(a===Vi)g=-(o+r)/(o-r),y=-2*o*r/(o-r);else if(a===$s)g=-o/(o-r),y=-o*r/(o-r);else throw new Error("THREE.Matrix4.makePerspective(): Invalid coordinate system: "+a);return c[0]=h,c[4]=0,c[8]=u,c[12]=0,c[1]=0,c[5]=d,c[9]=f,c[13]=0,c[2]=0,c[6]=0,c[10]=g,c[14]=y,c[3]=0,c[7]=0,c[11]=-1,c[15]=0,this}makeOrthographic(e,i,n,s,r,o,a=Vi,l=!1){let c=this.elements,h=2/(i-e),d=2/(n-s),u=-(i+e)/(i-e),f=-(n+s)/(n-s),g,y;if(l)g=1/(o-r),y=o/(o-r);else if(a===Vi)g=-2/(o-r),y=-(o+r)/(o-r);else if(a===$s)g=-1/(o-r),y=-r/(o-r);else throw new Error("THREE.Matrix4.makeOrthographic(): Invalid coordinate system: "+a);return c[0]=h,c[4]=0,c[8]=0,c[12]=u,c[1]=0,c[5]=d,c[9]=0,c[13]=f,c[2]=0,c[6]=0,c[10]=g,c[14]=y,c[3]=0,c[7]=0,c[11]=0,c[15]=1,this}equals(e){let i=this.elements,n=e.elements;for(let s=0;s<16;s++)if(i[s]!==n[s])return!1;return!0}fromArray(e,i=0){for(let n=0;n<16;n++)this.elements[n]=e[n+i];return this}toArray(e=[],i=0){let n=this.elements;return e[i]=n[0],e[i+1]=n[1],e[i+2]=n[2],e[i+3]=n[3],e[i+4]=n[4],e[i+5]=n[5],e[i+6]=n[6],e[i+7]=n[7],e[i+8]=n[8],e[i+9]=n[9],e[i+10]=n[10],e[i+11]=n[11],e[i+12]=n[12],e[i+13]=n[13],e[i+14]=n[14],e[i+15]=n[15],e}},Ls=new P,Xi=new at,N0=new P(0,0,0),k0=new P(1,1,1),Nn=new P,Do=new P,Di=new P,Du=new at,Lu=new vi,Bn=class t{constructor(e=0,i=0,n=0,s=t.DEFAULT_ORDER){this.isEuler=!0,this._x=e,this._y=i,this._z=n,this._order=s}get x(){return this._x}set x(e){this._x=e,this._onChangeCallback()}get y(){return this._y}set y(e){this._y=e,this._onChangeCallback()}get z(){return this._z}set z(e){this._z=e,this._onChangeCallback()}get order(){return this._order}set order(e){this._order=e,this._onChangeCallback()}set(e,i,n,s=this._order){return this._x=e,this._y=i,this._z=n,this._order=s,this._onChangeCallback(),this}clone(){return new this.constructor(this._x,this._y,this._z,this._order)}copy(e){return this._x=e._x,this._y=e._y,this._z=e._z,this._order=e._order,this._onChangeCallback(),this}setFromRotationMatrix(e,i=this._order,n=!0){let s=e.elements,r=s[0],o=s[4],a=s[8],l=s[1],c=s[5],h=s[9],d=s[2],u=s[6],f=s[10];switch(i){case"XYZ":this._y=Math.asin(je(a,-1,1)),Math.abs(a)<.9999999?(this._x=Math.atan2(-h,f),this._z=Math.atan2(-o,r)):(this._x=Math.atan2(u,c),this._z=0);break;case"YXZ":this._x=Math.asin(-je(h,-1,1)),Math.abs(h)<.9999999?(this._y=Math.atan2(a,f),this._z=Math.atan2(l,c)):(this._y=Math.atan2(-d,r),this._z=0);break;case"ZXY":this._x=Math.asin(je(u,-1,1)),Math.abs(u)<.9999999?(this._y=Math.atan2(-d,f),this._z=Math.atan2(-o,c)):(this._y=0,this._z=Math.atan2(l,r));break;case"ZYX":this._y=Math.asin(-je(d,-1,1)),Math.abs(d)<.9999999?(this._x=Math.atan2(u,f),this._z=Math.atan2(l,r)):(this._x=0,this._z=Math.atan2(-o,c));break;case"YZX":this._z=Math.asin(je(l,-1,1)),Math.abs(l)<.9999999?(this._x=Math.atan2(-h,c),this._y=Math.atan2(-d,r)):(this._x=0,this._y=Math.atan2(a,f));break;case"XZY":this._z=Math.asin(-je(o,-1,1)),Math.abs(o)<.9999999?(this._x=Math.atan2(u,c),this._y=Math.atan2(a,r)):(this._x=Math.atan2(-h,f),this._y=0);break;default:Ne("Euler: .setFromRotationMatrix() encountered an unknown order: "+i)}return this._order=i,n===!0&&this._onChangeCallback(),this}setFromQuaternion(e,i,n){return Du.makeRotationFromQuaternion(e),this.setFromRotationMatrix(Du,i,n)}setFromVector3(e,i=this._order){return this.set(e.x,e.y,e.z,i)}reorder(e){return Lu.setFromEuler(this),this.setFromQuaternion(Lu,e)}equals(e){return e._x===this._x&&e._y===this._y&&e._z===this._z&&e._order===this._order}fromArray(e){return this._x=e[0],this._y=e[1],this._z=e[2],e[3]!==void 0&&(this._order=e[3]),this._onChangeCallback(),this}toArray(e=[],i=0){return e[i]=this._x,e[i+1]=this._y,e[i+2]=this._z,e[i+3]=this._order,e}_onChange(e){return this._onChangeCallback=e,this}_onChangeCallback(){}*[Symbol.iterator](){yield this._x,yield this._y,yield this._z,yield this._order}};Bn.DEFAULT_ORDER="XYZ";var tr=class{constructor(){this.mask=1}set(e){this.mask=(1<<e|0)>>>0}enable(e){this.mask|=1<<e|0}enableAll(){this.mask=-1}toggle(e){this.mask^=1<<e|0}disable(e){this.mask&=~(1<<e|0)}disableAll(){this.mask=0}test(e){return(this.mask&e.mask)!==0}isEnabled(e){return(this.mask&(1<<e|0))!==0}},F0=0,Uu=new P,Us=new vi,un=new at,Lo=new P,Rr=new P,z0=new P,O0=new vi,Nu=new P(1,0,0),ku=new P(0,1,0),Fu=new P(0,0,1),zu={type:"added"},B0={type:"removed"},Ns={type:"childadded",child:null},Ql={type:"childremoved",child:null},Qt=class t extends Zi{constructor(){super(),this.isObject3D=!0,Object.defineProperty(this,"id",{value:F0++}),this.uuid=mr(),this.name="",this.type="Object3D",this.parent=null,this.children=[],this.up=t.DEFAULT_UP.clone();let e=new P,i=new Bn,n=new vi,s=new P(1,1,1);function r(){n.setFromEuler(i,!1)}function o(){i.setFromQuaternion(n,void 0,!1)}i._onChange(r),n._onChange(o),Object.defineProperties(this,{position:{configurable:!0,enumerable:!0,value:e},rotation:{configurable:!0,enumerable:!0,value:i},quaternion:{configurable:!0,enumerable:!0,value:n},scale:{configurable:!0,enumerable:!0,value:s},modelViewMatrix:{value:new at},normalMatrix:{value:new Oe}}),this.matrix=new at,this.matrixWorld=new at,this.matrixAutoUpdate=t.DEFAULT_MATRIX_AUTO_UPDATE,this.matrixWorldAutoUpdate=t.DEFAULT_MATRIX_WORLD_AUTO_UPDATE,this.matrixWorldNeedsUpdate=!1,this.layers=new tr,this.visible=!0,this.castShadow=!1,this.receiveShadow=!1,this.frustumCulled=!0,this.renderOrder=0,this.animations=[],this.customDepthMaterial=void 0,this.customDistanceMaterial=void 0,this.static=!1,this.userData={},this.pivot=null}onBeforeShadow(){}onAfterShadow(){}onBeforeRender(){}onAfterRender(){}applyMatrix4(e){this.matrixAutoUpdate&&this.updateMatrix(),this.matrix.premultiply(e),this.matrix.decompose(this.position,this.quaternion,this.scale),this.pivot!==null&&this.position.copy(this.pivot).applyMatrix4(this.matrix).sub(this.pivot)}applyQuaternion(e){return this.quaternion.premultiply(e),this}setRotationFromAxisAngle(e,i){this.quaternion.setFromAxisAngle(e,i)}setRotationFromEuler(e){this.quaternion.setFromEuler(e,!0)}setRotationFromMatrix(e){this.quaternion.setFromRotationMatrix(e)}setRotationFromQuaternion(e){this.quaternion.copy(e)}rotateOnAxis(e,i){return Us.setFromAxisAngle(e,i),this.quaternion.multiply(Us),this}rotateOnWorldAxis(e,i){return Us.setFromAxisAngle(e,i),this.quaternion.premultiply(Us),this}rotateX(e){return this.rotateOnAxis(Nu,e)}rotateY(e){return this.rotateOnAxis(ku,e)}rotateZ(e){return this.rotateOnAxis(Fu,e)}translateOnAxis(e,i){return Uu.copy(e).applyQuaternion(this.quaternion),this.position.add(Uu.multiplyScalar(i)),this}translateX(e){return this.translateOnAxis(Nu,e)}translateY(e){return this.translateOnAxis(ku,e)}translateZ(e){return this.translateOnAxis(Fu,e)}localToWorld(e){return this.updateWorldMatrix(!0,!1),e.applyMatrix4(this.matrixWorld)}worldToLocal(e){return this.updateWorldMatrix(!0,!1),e.applyMatrix4(un.copy(this.matrixWorld).invert())}lookAt(e,i,n){e.isVector3?Lo.copy(e):Lo.set(e,i,n);let s=this.parent;this.updateWorldMatrix(!0,!1),Rr.setFromMatrixPosition(this.matrixWorld),this.isCamera||this.isLight?un.lookAt(Rr,Lo,this.up):un.lookAt(Lo,Rr,this.up),this.quaternion.setFromRotationMatrix(un),s&&(un.extractRotation(s.matrixWorld),Us.setFromRotationMatrix(un),this.quaternion.premultiply(Us.invert()))}add(e){if(arguments.length>1){for(let i=0;i<arguments.length;i++)this.add(arguments[i]);return this}return e===this?(Fe("Object3D.add: object can't be added as a child of itself.",e),this):(e&&e.isObject3D?(e.removeFromParent(),e.parent=this,this.children.push(e),e.dispatchEvent(zu),Ns.child=e,this.dispatchEvent(Ns),Ns.child=null):Fe("Object3D.add: object not an instance of THREE.Object3D.",e),this)}remove(e){if(arguments.length>1){for(let n=0;n<arguments.length;n++)this.remove(arguments[n]);return this}let i=this.children.indexOf(e);return i!==-1&&(e.parent=null,this.children.splice(i,1),e.dispatchEvent(B0),Ql.child=e,this.dispatchEvent(Ql),Ql.child=null),this}removeFromParent(){let e=this.parent;return e!==null&&e.remove(this),this}clear(){return this.remove(...this.children)}attach(e){return this.updateWorldMatrix(!0,!1),un.copy(this.matrixWorld).invert(),e.parent!==null&&(e.parent.updateWorldMatrix(!0,!1),un.multiply(e.parent.matrixWorld)),e.applyMatrix4(un),e.removeFromParent(),e.parent=this,this.children.push(e),e.updateWorldMatrix(!1,!0),e.dispatchEvent(zu),Ns.child=e,this.dispatchEvent(Ns),Ns.child=null,this}getObjectById(e){return this.getObjectByProperty("id",e)}getObjectByName(e){return this.getObjectByProperty("name",e)}getObjectByProperty(e,i){if(this[e]===i)return this;for(let n=0,s=this.children.length;n<s;n++){let o=this.children[n].getObjectByProperty(e,i);if(o!==void 0)return o}}getObjectsByProperty(e,i,n=[]){this[e]===i&&n.push(this);let s=this.children;for(let r=0,o=s.length;r<o;r++)s[r].getObjectsByProperty(e,i,n);return n}getWorldPosition(e){return this.updateWorldMatrix(!0,!1),e.setFromMatrixPosition(this.matrixWorld)}getWorldQuaternion(e){return this.updateWorldMatrix(!0,!1),this.matrixWorld.decompose(Rr,e,z0),e}getWorldScale(e){return this.updateWorldMatrix(!0,!1),this.matrixWorld.decompose(Rr,O0,e),e}getWorldDirection(e){this.updateWorldMatrix(!0,!1);let i=this.matrixWorld.elements;return e.set(i[8],i[9],i[10]).normalize()}raycast(){}intersectsFrustum(){return!0}traverse(e){e(this);let i=this.children;for(let n=0,s=i.length;n<s;n++)i[n].traverse(e)}traverseVisible(e){if(this.visible===!1)return;e(this);let i=this.children;for(let n=0,s=i.length;n<s;n++)i[n].traverseVisible(e)}traverseAncestors(e){let i=this.parent;i!==null&&(e(i),i.traverseAncestors(e))}updateMatrix(){this.matrix.compose(this.position,this.quaternion,this.scale);let e=this.pivot;if(e!==null){let i=e.x,n=e.y,s=e.z,r=this.matrix.elements;r[12]+=i-r[0]*i-r[4]*n-r[8]*s,r[13]+=n-r[1]*i-r[5]*n-r[9]*s,r[14]+=s-r[2]*i-r[6]*n-r[10]*s}this.matrixWorldNeedsUpdate=!0}updateMatrixWorld(e){this.matrixAutoUpdate&&this.updateMatrix(),(this.matrixWorldNeedsUpdate||e)&&(this.matrixWorldAutoUpdate===!0&&(this.parent===null?this.matrixWorld.copy(this.matrix):this.matrixWorld.multiplyMatrices(this.parent.matrixWorld,this.matrix)),this.matrixWorldNeedsUpdate=!1,e=!0);let i=this.children;for(let n=0,s=i.length;n<s;n++)i[n].updateMatrixWorld(e)}updateWorldMatrix(e,i,n=!1){let s=this.parent;if(e===!0&&s!==null&&s.updateWorldMatrix(!0,!1),this.matrixAutoUpdate&&this.updateMatrix(),(this.matrixWorldNeedsUpdate||n)&&(this.matrixWorldAutoUpdate===!0&&(this.parent===null?this.matrixWorld.copy(this.matrix):this.matrixWorld.multiplyMatrices(this.parent.matrixWorld,this.matrix)),this.matrixWorldNeedsUpdate=!1,n=!0),i===!0){let r=this.children;for(let o=0,a=r.length;o<a;o++)r[o].updateWorldMatrix(!1,!0,n)}}toJSON(e){let i=e===void 0||typeof e=="string",n={};i&&(e={geometries:{},materials:{},textures:{},images:{},shapes:{},skeletons:{},animations:{},nodes:{}},n.metadata={version:4.7,type:"Object",generator:"Object3D.toJSON"});let s={};s.uuid=this.uuid,s.type=this.type,s.name=this.name,s.castShadow=this.castShadow,s.receiveShadow=this.receiveShadow,s.visible=this.visible,s.frustumCulled=this.frustumCulled,s.renderOrder=this.renderOrder,s.static=this.static,s.matrixAutoUpdate=this.matrixAutoUpdate,Object.keys(this.userData).length>0&&(s.userData=this.userData),s.layers=this.layers.mask,s.matrix=this.matrix.toArray(),s.up=this.up.toArray(),this.pivot!==null&&(s.pivot=this.pivot.toArray()),this.morphTargetDictionary!==void 0&&(s.morphTargetDictionary=Object.assign({},this.morphTargetDictionary)),this.morphTargetInfluences!==void 0&&(s.morphTargetInfluences=this.morphTargetInfluences.slice()),this.isInstancedMesh&&(s.type="InstancedMesh",s.count=this.count,s.instanceMatrix=this.instanceMatrix.toJSON(),this.instanceColor!==null&&(s.instanceColor=this.instanceColor.toJSON())),this.isBatchedMesh&&(s.type="BatchedMesh",s.perObjectFrustumCulled=this.perObjectFrustumCulled,s.sortObjects=this.sortObjects,s.drawRanges=this._drawRanges,s.reservedRanges=this._reservedRanges,s.geometryInfo=this._geometryInfo.map(a=>({...a,boundingBox:a.boundingBox?a.boundingBox.toJSON():void 0,boundingSphere:a.boundingSphere?a.boundingSphere.toJSON():void 0})),s.instanceInfo=this._instanceInfo.map(a=>({...a})),s.availableInstanceIds=this._availableInstanceIds.slice(),s.availableGeometryIds=this._availableGeometryIds.slice(),s.nextIndexStart=this._nextIndexStart,s.nextVertexStart=this._nextVertexStart,s.geometryCount=this._geometryCount,s.maxInstanceCount=this._maxInstanceCount,s.maxVertexCount=this._maxVertexCount,s.maxIndexCount=this._maxIndexCount,s.geometryInitialized=this._geometryInitialized,s.matricesTexture=this._matricesTexture.toJSON(e),s.indirectTexture=this._indirectTexture.toJSON(e),this._colorsTexture!==null&&(s.colorsTexture=this._colorsTexture.toJSON(e)),this.boundingSphere!==null&&(s.boundingSphere=this.boundingSphere.toJSON()),this.boundingBox!==null&&(s.boundingBox=this.boundingBox.toJSON()));function r(a,l){return a[l.uuid]===void 0&&(a[l.uuid]=l.toJSON(e)),l.uuid}if(this.isScene)this.background&&(this.background.isColor?s.background=this.background.toJSON():this.background.isTexture&&(s.background=this.background.toJSON(e).uuid)),this.environment&&this.environment.isTexture&&this.environment.isRenderTargetTexture!==!0&&(s.environment=this.environment.toJSON(e).uuid);else if(this.isMesh||this.isLine||this.isPoints){s.geometry=r(e.geometries,this.geometry);let a=this.geometry.parameters;if(a!==void 0&&a.shapes!==void 0){let l=a.shapes;if(Array.isArray(l))for(let c=0,h=l.length;c<h;c++){let d=l[c];r(e.shapes,d)}else r(e.shapes,l)}}if(this.isSkinnedMesh&&(s.bindMode=this.bindMode,s.bindMatrix=this.bindMatrix.toArray(),this.skeleton!==void 0&&(r(e.skeletons,this.skeleton),s.skeleton=this.skeleton.uuid)),this.material!==void 0)if(Array.isArray(this.material)){let a=[];for(let l=0,c=this.material.length;l<c;l++)a.push(r(e.materials,this.material[l]));s.material=a}else s.material=r(e.materials,this.material);if(this.children.length>0){s.children=[];for(let a=0;a<this.children.length;a++)s.children.push(this.children[a].toJSON(e).object)}if(this.animations.length>0){s.animations=[];for(let a=0;a<this.animations.length;a++){let l=this.animations[a];s.animations.push(r(e.animations,l))}}if(i){let a=o(e.geometries),l=o(e.materials),c=o(e.textures),h=o(e.images),d=o(e.shapes),u=o(e.skeletons),f=o(e.animations),g=o(e.nodes);a.length>0&&(n.geometries=a),l.length>0&&(n.materials=l),c.length>0&&(n.textures=c),h.length>0&&(n.images=h),d.length>0&&(n.shapes=d),u.length>0&&(n.skeletons=u),f.length>0&&(n.animations=f),g.length>0&&(n.nodes=g)}return n.object=s,n;function o(a){let l=[];for(let c in a){let h=a[c];delete h.metadata,l.push(h)}return l}}clone(e){return new this.constructor().copy(this,e)}copy(e,i=!0){if(this.name=e.name,this.up.copy(e.up),this.position.copy(e.position),this.rotation.order=e.rotation.order,this.quaternion.copy(e.quaternion),this.scale.copy(e.scale),this.pivot=e.pivot!==null?e.pivot.clone():null,this.matrix.copy(e.matrix),this.matrixWorld.copy(e.matrixWorld),this.matrixAutoUpdate=e.matrixAutoUpdate,this.matrixWorldAutoUpdate=e.matrixWorldAutoUpdate,this.matrixWorldNeedsUpdate=e.matrixWorldNeedsUpdate,this.layers.mask=e.layers.mask,this.visible=e.visible,this.castShadow=e.castShadow,this.receiveShadow=e.receiveShadow,this.frustumCulled=e.frustumCulled,this.renderOrder=e.renderOrder,this.static=e.static,this.animations=e.animations.slice(),this.userData=JSON.parse(JSON.stringify(e.userData)),i===!0)for(let n=0;n<e.children.length;n++){let s=e.children[n];this.add(s.clone())}return this}dispose(){this.dispatchEvent({type:"dispose"})}};Qt.DEFAULT_UP=new P(0,1,0);Qt.DEFAULT_MATRIX_AUTO_UPDATE=!0;Qt.DEFAULT_MATRIX_WORLD_AUTO_UPDATE=!0;var Yt=class extends Qt{constructor(){super(),this.isGroup=!0,this.type="Group"}},H0={type:"move"},ir=class{constructor(){this._targetRay=null,this._grip=null,this._hand=null}getHandSpace(){return this._hand===null&&(this._hand=new Yt,this._hand.matrixAutoUpdate=!1,this._hand.visible=!1,this._hand.joints={},this._hand.inputState={pinching:!1}),this._hand}getTargetRaySpace(){return this._targetRay===null&&(this._targetRay=new Yt,this._targetRay.matrixAutoUpdate=!1,this._targetRay.visible=!1,this._targetRay.hasLinearVelocity=!1,this._targetRay.linearVelocity=new P,this._targetRay.hasAngularVelocity=!1,this._targetRay.angularVelocity=new P),this._targetRay}getGripSpace(){return this._grip===null&&(this._grip=new Yt,this._grip.matrixAutoUpdate=!1,this._grip.visible=!1,this._grip.hasLinearVelocity=!1,this._grip.linearVelocity=new P,this._grip.hasAngularVelocity=!1,this._grip.angularVelocity=new P,this._grip.eventsEnabled=!1),this._grip}dispatchEvent(e){return this._targetRay!==null&&this._targetRay.dispatchEvent(e),this._grip!==null&&this._grip.dispatchEvent(e),this._hand!==null&&this._hand.dispatchEvent(e),this}connect(e){if(e&&e.hand){let i=this._hand;if(i)for(let n of e.hand.values())this._getHandJoint(i,n)}return this.dispatchEvent({type:"connected",data:e}),this}disconnect(e){return this.dispatchEvent({type:"disconnected",data:e}),this._targetRay!==null&&(this._targetRay.visible=!1),this._grip!==null&&(this._grip.visible=!1),this._hand!==null&&(this._hand.visible=!1),this}update(e,i,n){let s=null,r=null,o=null,a=this._targetRay,l=this._grip,c=this._hand;if(e&&i.session.visibilityState!=="visible-blurred"){if(c&&e.hand){o=!0;for(let y of e.hand.values()){let m=i.getJointPose(y,n),p=this._getHandJoint(c,y);m!==null&&(p.matrix.fromArray(m.transform.matrix),p.matrix.decompose(p.position,p.quaternion,p.scale),p.matrixWorldNeedsUpdate=!0,p.jointRadius=m.radius),p.visible=m!==null}let h=c.joints["index-finger-tip"],d=c.joints["thumb-tip"],u=h.position.distanceTo(d.position),f=.02,g=.005;c.inputState.pinching&&u>f+g?(c.inputState.pinching=!1,this.dispatchEvent({type:"pinchend",handedness:e.handedness,target:this})):!c.inputState.pinching&&u<=f-g&&(c.inputState.pinching=!0,this.dispatchEvent({type:"pinchstart",handedness:e.handedness,target:this}))}else l!==null&&e.gripSpace&&(r=i.getPose(e.gripSpace,n),r!==null&&(l.matrix.fromArray(r.transform.matrix),l.matrix.decompose(l.position,l.quaternion,l.scale),l.matrixWorldNeedsUpdate=!0,r.linearVelocity?(l.hasLinearVelocity=!0,l.linearVelocity.copy(r.linearVelocity)):l.hasLinearVelocity=!1,r.angularVelocity?(l.hasAngularVelocity=!0,l.angularVelocity.copy(r.angularVelocity)):l.hasAngularVelocity=!1,l.eventsEnabled&&l.dispatchEvent({type:"gripUpdated",data:e,target:this})));a!==null&&(s=i.getPose(e.targetRaySpace,n),s===null&&r!==null&&(s=r),s!==null&&(a.matrix.fromArray(s.transform.matrix),a.matrix.decompose(a.position,a.quaternion,a.scale),a.matrixWorldNeedsUpdate=!0,s.linearVelocity?(a.hasLinearVelocity=!0,a.linearVelocity.copy(s.linearVelocity)):a.hasLinearVelocity=!1,s.angularVelocity?(a.hasAngularVelocity=!0,a.angularVelocity.copy(s.angularVelocity)):a.hasAngularVelocity=!1,this.dispatchEvent(H0)))}return a!==null&&(a.visible=s!==null),l!==null&&(l.visible=r!==null),c!==null&&(c.visible=o!==null),this}_getHandJoint(e,i){if(e.joints[i.jointName]===void 0){let n=new Yt;n.matrixAutoUpdate=!1,n.visible=!1,e.joints[i.jointName]=n,e.add(n)}return e.joints[i.jointName]}},Hd={aliceblue:15792383,antiquewhite:16444375,aqua:65535,aquamarine:8388564,azure:15794175,beige:16119260,bisque:16770244,black:0,blanchedalmond:16772045,blue:255,blueviolet:9055202,brown:10824234,burlywood:14596231,cadetblue:6266528,chartreuse:8388352,chocolate:13789470,coral:16744272,cornflowerblue:6591981,cornsilk:16775388,crimson:14423100,cyan:65535,darkblue:139,darkcyan:35723,darkgoldenrod:12092939,darkgray:11119017,darkgreen:25600,darkgrey:11119017,darkkhaki:12433259,darkmagenta:9109643,darkolivegreen:5597999,darkorange:16747520,darkorchid:10040012,darkred:9109504,darksalmon:15308410,darkseagreen:9419919,darkslateblue:4734347,darkslategray:3100495,darkslategrey:3100495,darkturquoise:52945,darkviolet:9699539,deeppink:16716947,deepskyblue:49151,dimgray:6908265,dimgrey:6908265,dodgerblue:2003199,firebrick:11674146,floralwhite:16775920,forestgreen:2263842,fuchsia:16711935,gainsboro:14474460,ghostwhite:16316671,gold:16766720,goldenrod:14329120,gray:8421504,green:32768,greenyellow:11403055,grey:8421504,honeydew:15794160,hotpink:16738740,indianred:13458524,indigo:4915330,ivory:16777200,khaki:15787660,lavender:15132410,lavenderblush:16773365,lawngreen:8190976,lemonchiffon:16775885,lightblue:11393254,lightcoral:15761536,lightcyan:14745599,lightgoldenrodyellow:16448210,lightgray:13882323,lightgreen:9498256,lightgrey:13882323,lightpink:16758465,lightsalmon:16752762,lightseagreen:2142890,lightskyblue:8900346,lightslategray:7833753,lightslategrey:7833753,lightsteelblue:11584734,lightyellow:16777184,lime:65280,limegreen:3329330,linen:16445670,magenta:16711935,maroon:8388608,mediumaquamarine:6737322,mediumblue:205,mediumorchid:12211667,mediumpurple:9662683,mediumseagreen:3978097,mediumslateblue:8087790,mediumspringgreen:64154,mediumturquoise:4772300,mediumvioletred:13047173,midnightblue:1644912,mintcream:16121850,mistyrose:16770273,moccasin:16770229,navajowhite:16768685,navy:128,oldlace:16643558,olive:8421376,olivedrab:7048739,orange:16753920,orangered:16729344,orchid:14315734,palegoldenrod:15657130,palegreen:10025880,paleturquoise:11529966,palevioletred:14381203,papayawhip:16773077,peachpuff:16767673,peru:13468991,pink:16761035,plum:14524637,powderblue:11591910,purple:8388736,rebeccapurple:6697881,red:16711680,rosybrown:12357519,royalblue:4286945,saddlebrown:9127187,salmon:16416882,sandybrown:16032864,seagreen:3050327,seashell:16774638,sienna:10506797,silver:12632256,skyblue:8900331,slateblue:6970061,slategray:7372944,slategrey:7372944,snow:16775930,springgreen:65407,steelblue:4620980,tan:13808780,teal:32896,thistle:14204888,tomato:16737095,turquoise:4251856,violet:15631086,wheat:16113331,white:16777215,whitesmoke:16119285,yellow:16776960,yellowgreen:10145074},kn={h:0,s:0,l:0},Uo={h:0,s:0,l:0};function ec(t,e,i){return i<0&&(i+=1),i>1&&(i-=1),i<1/6?t+(e-t)*6*i:i<1/2?e:i<2/3?t+(e-t)*6*(2/3-i):t}var L=class{constructor(e,i,n){return this.isColor=!0,this.r=1,this.g=1,this.b=1,this.set(e,i,n)}set(e,i,n){if(i===void 0&&n===void 0){let s=e;s&&s.isColor?this.copy(s):typeof s=="number"?this.setHex(s):typeof s=="string"&&this.setStyle(s)}else this.setRGB(e,i,n);return this}setScalar(e){return this.r=e,this.g=e,this.b=e,this}setHex(e,i=mi){return e=Math.floor(e),this.r=(e>>16&255)/255,this.g=(e>>8&255)/255,this.b=(e&255)/255,Ze.colorSpaceToWorking(this,i),this}setRGB(e,i,n,s=Ze.workingColorSpace){return this.r=e,this.g=i,this.b=n,Ze.colorSpaceToWorking(this,s),this}setHSL(e,i,n,s=Ze.workingColorSpace){if(e=qc(e,1),i=je(i,0,1),n=je(n,0,1),i===0)this.r=this.g=this.b=n;else{let r=n<=.5?n*(1+i):n+i-n*i,o=2*n-r;this.r=ec(o,r,e+1/3),this.g=ec(o,r,e),this.b=ec(o,r,e-1/3)}return Ze.colorSpaceToWorking(this,s),this}setStyle(e,i=mi){function n(r){r!==void 0&&parseFloat(r)<1&&Ne("Color: Alpha component of "+e+" will be ignored.")}let s;if(s=/^(\w+)\(([^\)]*)\)/.exec(e)){let r,o=s[1],a=s[2];switch(o){case"rgb":case"rgba":if(r=/^\s*(\d+)\s*,\s*(\d+)\s*,\s*(\d+)\s*(?:,\s*(\d+(?:\.\d+)?|\.\d+)\s*)?$/.exec(a))return n(r[4]),this.setRGB(Math.min(255,parseInt(r[1],10))/255,Math.min(255,parseInt(r[2],10))/255,Math.min(255,parseInt(r[3],10))/255,i);if(r=/^\s*(\d+(?:\.\d+)?|\.\d+)\%\s*,\s*(\d+(?:\.\d+)?|\.\d+)\%\s*,\s*(\d+(?:\.\d+)?|\.\d+)\%\s*(?:,\s*(\d+(?:\.\d+)?|\.\d+)\s*)?$/.exec(a))return n(r[4]),this.setRGB(Math.min(100,parseFloat(r[1]))/100,Math.min(100,parseFloat(r[2]))/100,Math.min(100,parseFloat(r[3]))/100,i);break;case"hsl":case"hsla":if(r=/^\s*([+-]?(?:\d+(?:\.\d+)?|\.\d+))\s*,\s*(\d+(?:\.\d+)?|\.\d+)\%\s*,\s*(\d+(?:\.\d+)?|\.\d+)\%\s*(?:,\s*(\d+(?:\.\d+)?|\.\d+)\s*)?$/.exec(a))return n(r[4]),this.setHSL(parseFloat(r[1])/360,parseFloat(r[2])/100,parseFloat(r[3])/100,i);break;default:Ne("Color: Unknown color model "+e)}}else if(s=/^\#([A-Fa-f\d]+)$/.exec(e)){let r=s[1],o=r.length;if(o===3)return this.setRGB(parseInt(r.charAt(0),16)/15,parseInt(r.charAt(1),16)/15,parseInt(r.charAt(2),16)/15,i);if(o===6)return this.setHex(parseInt(r,16),i);Ne("Color: Invalid hex color "+e)}else if(e&&e.length>0)return this.setColorName(e,i);return this}setColorName(e,i=mi){let n=Hd[e.toLowerCase()];return n!==void 0?this.setHex(n,i):Ne("Color: Unknown color "+e),this}clone(){return new this.constructor(this.r,this.g,this.b)}copy(e){return this.r=e.r,this.g=e.g,this.b=e.b,this}copySRGBToLinear(e){return this.r=yn(e.r),this.g=yn(e.g),this.b=yn(e.b),this}copyLinearToSRGB(e){return this.r=qs(e.r),this.g=qs(e.g),this.b=qs(e.b),this}convertSRGBToLinear(){return this.copySRGBToLinear(this),this}convertLinearToSRGB(){return this.copyLinearToSRGB(this),this}getHex(e=mi){return Ze.workingToColorSpace(oi.copy(this),e),Math.round(je(oi.r*255,0,255))*65536+Math.round(je(oi.g*255,0,255))*256+Math.round(je(oi.b*255,0,255))}getHexString(e=mi){return("000000"+this.getHex(e).toString(16)).slice(-6)}getHSL(e,i=Ze.workingColorSpace){Ze.workingToColorSpace(oi.copy(this),i);let n=oi.r,s=oi.g,r=oi.b,o=Math.max(n,s,r),a=Math.min(n,s,r),l,c,h=(a+o)/2;if(a===o)l=0,c=0;else{let d=o-a;switch(c=h<=.5?d/(o+a):d/(2-o-a),o){case n:l=(s-r)/d+(s<r?6:0);break;case s:l=(r-n)/d+2;break;case r:l=(n-s)/d+4;break}l/=6}return e.h=l,e.s=c,e.l=h,e}getRGB(e,i=Ze.workingColorSpace){return Ze.workingToColorSpace(oi.copy(this),i),e.r=oi.r,e.g=oi.g,e.b=oi.b,e}getStyle(e=mi){Ze.workingToColorSpace(oi.copy(this),e);let i=oi.r,n=oi.g,s=oi.b;return e!==mi?`color(${e} ${i.toFixed(3)} ${n.toFixed(3)} ${s.toFixed(3)})`:`rgb(${Math.round(i*255)},${Math.round(n*255)},${Math.round(s*255)})`}offsetHSL(e,i,n){return this.getHSL(kn),this.setHSL(kn.h+e,kn.s+i,kn.l+n)}add(e){return this.r+=e.r,this.g+=e.g,this.b+=e.b,this}addColors(e,i){return this.r=e.r+i.r,this.g=e.g+i.g,this.b=e.b+i.b,this}addScalar(e){return this.r+=e,this.g+=e,this.b+=e,this}sub(e){return this.r=Math.max(0,this.r-e.r),this.g=Math.max(0,this.g-e.g),this.b=Math.max(0,this.b-e.b),this}multiply(e){return this.r*=e.r,this.g*=e.g,this.b*=e.b,this}multiplyScalar(e){return this.r*=e,this.g*=e,this.b*=e,this}lerp(e,i){return this.r+=(e.r-this.r)*i,this.g+=(e.g-this.g)*i,this.b+=(e.b-this.b)*i,this}lerpColors(e,i,n){return this.r=e.r+(i.r-e.r)*n,this.g=e.g+(i.g-e.g)*n,this.b=e.b+(i.b-e.b)*n,this}lerpHSL(e,i){this.getHSL(kn),e.getHSL(Uo);let n=Ur(kn.h,Uo.h,i),s=Ur(kn.s,Uo.s,i),r=Ur(kn.l,Uo.l,i);return this.setHSL(n,s,r),this}setFromVector3(e){return this.r=e.x,this.g=e.y,this.b=e.z,this}applyMatrix3(e){let i=this.r,n=this.g,s=this.b,r=e.elements;return this.r=r[0]*i+r[3]*n+r[6]*s,this.g=r[1]*i+r[4]*n+r[7]*s,this.b=r[2]*i+r[5]*n+r[8]*s,this}equals(e){return e.r===this.r&&e.g===this.g&&e.b===this.b}fromArray(e,i=0){return this.r=e[i],this.g=e[i+1],this.b=e[i+2],this}toArray(e=[],i=0){return e[i]=this.r,e[i+1]=this.g,e[i+2]=this.b,e}fromBufferAttribute(e,i){return this.r=e.getX(i),this.g=e.getY(i),this.b=e.getZ(i),this}toJSON(){return this.getHex()}*[Symbol.iterator](){yield this.r,yield this.g,yield this.b}},oi=new L;L.NAMES=Hd;var Hn=class extends Qt{constructor(){super(),this.isScene=!0,this.type="Scene",this.background=null,this.environment=null,this.fog=null,this.backgroundBlurriness=0,this.backgroundIntensity=1,this.backgroundRotation=new Bn,this.environmentIntensity=1,this.environmentRotation=new Bn,this.overrideMaterial=null,typeof __THREE_DEVTOOLS__<"u"&&__THREE_DEVTOOLS__.dispatchEvent(new CustomEvent("observe",{detail:this}))}copy(e,i){return super.copy(e,i),this.background=e.background!==null?e.background.clone():null,this.environment=e.environment!==null?e.environment.clone():null,this.fog=e.fog!==null?e.fog.clone():null,this.backgroundBlurriness=e.backgroundBlurriness,this.backgroundIntensity=e.backgroundIntensity,this.backgroundRotation.copy(e.backgroundRotation),this.environmentIntensity=e.environmentIntensity,this.environmentRotation.copy(e.environmentRotation),this.overrideMaterial=e.overrideMaterial!==null?e.overrideMaterial.clone():null,this.matrixAutoUpdate=e.matrixAutoUpdate,this}toJSON(e){let i=super.toJSON(e);return this.fog!==null&&(i.object.fog=this.fog.toJSON()),i.object.backgroundBlurriness=this.backgroundBlurriness,i.object.backgroundIntensity=this.backgroundIntensity,i.object.backgroundRotation=this.backgroundRotation.toArray(),i.object.environmentIntensity=this.environmentIntensity,i.object.environmentRotation=this.environmentRotation.toArray(),i}},qi=new P,dn=new P,tc=new P,fn=new P,ks=new P,Fs=new P,Ou=new P,ic=new P,nc=new P,sc=new P,rc=new yt,oc=new yt,ac=new yt,gn=class t{constructor(e=new P,i=new P,n=new P){this.a=e,this.b=i,this.c=n}static getNormal(e,i,n,s){s.subVectors(n,i),qi.subVectors(e,i),s.cross(qi);let r=s.lengthSq();return r>0?s.multiplyScalar(1/Math.sqrt(r)):s.set(0,0,0)}static getBarycoord(e,i,n,s,r){qi.subVectors(s,i),dn.subVectors(n,i),tc.subVectors(e,i);let o=qi.dot(qi),a=qi.dot(dn),l=qi.dot(tc),c=dn.dot(dn),h=dn.dot(tc),d=o*c-a*a;if(d===0)return r.set(0,0,0),null;let u=1/d,f=(c*l-a*h)*u,g=(o*h-a*l)*u;return r.set(1-f-g,g,f)}static containsPoint(e,i,n,s){return this.getBarycoord(e,i,n,s,fn)===null?!1:fn.x>=0&&fn.y>=0&&fn.x+fn.y<=1}static getInterpolation(e,i,n,s,r,o,a,l){return this.getBarycoord(e,i,n,s,fn)===null?(l.x=0,l.y=0,"z"in l&&(l.z=0),"w"in l&&(l.w=0),null):(l.setScalar(0),l.addScaledVector(r,fn.x),l.addScaledVector(o,fn.y),l.addScaledVector(a,fn.z),l)}static getInterpolatedAttribute(e,i,n,s,r,o){return rc.setScalar(0),oc.setScalar(0),ac.setScalar(0),rc.fromBufferAttribute(e,i),oc.fromBufferAttribute(e,n),ac.fromBufferAttribute(e,s),o.setScalar(0),o.addScaledVector(rc,r.x),o.addScaledVector(oc,r.y),o.addScaledVector(ac,r.z),o}static isFrontFacing(e,i,n,s){return qi.subVectors(n,i),dn.subVectors(e,i),qi.cross(dn).dot(s)<0}set(e,i,n){return this.a.copy(e),this.b.copy(i),this.c.copy(n),this}setFromPointsAndIndices(e,i,n,s){return this.a.copy(e[i]),this.b.copy(e[n]),this.c.copy(e[s]),this}setFromAttributeAndIndices(e,i,n,s){return this.a.fromBufferAttribute(e,i),this.b.fromBufferAttribute(e,n),this.c.fromBufferAttribute(e,s),this}clone(){return new this.constructor().copy(this)}copy(e){return this.a.copy(e.a),this.b.copy(e.b),this.c.copy(e.c),this}getArea(){return qi.subVectors(this.c,this.b),dn.subVectors(this.a,this.b),qi.cross(dn).length()*.5}getMidpoint(e){return e.addVectors(this.a,this.b).add(this.c).multiplyScalar(1/3)}getNormal(e){return t.getNormal(this.a,this.b,this.c,e)}getPlane(e){return e.setFromCoplanarPoints(this.a,this.b,this.c)}getBarycoord(e,i){return t.getBarycoord(e,this.a,this.b,this.c,i)}getInterpolation(e,i,n,s,r){return t.getInterpolation(e,this.a,this.b,this.c,i,n,s,r)}containsPoint(e){return t.containsPoint(e,this.a,this.b,this.c)}isFrontFacing(e){return t.isFrontFacing(this.a,this.b,this.c,e)}intersectsBox(e){return e.intersectsTriangle(this)}closestPointToPoint(e,i){let n=this.a,s=this.b,r=this.c,o,a;ks.subVectors(s,n),Fs.subVectors(r,n),ic.subVectors(e,n);let l=ks.dot(ic),c=Fs.dot(ic);if(l<=0&&c<=0)return i.copy(n);nc.subVectors(e,s);let h=ks.dot(nc),d=Fs.dot(nc);if(h>=0&&d<=h)return i.copy(s);let u=l*d-h*c;if(u<=0&&l>=0&&h<=0&&l-h>0)return o=l/(l-h),i.copy(n).addScaledVector(ks,o);sc.subVectors(e,r);let f=ks.dot(sc),g=Fs.dot(sc);if(g>=0&&f<=g)return i.copy(r);let y=f*c-l*g;if(y<=0&&c>=0&&g<=0)return a=c/(c-g),i.copy(n).addScaledVector(Fs,a);let m=h*g-f*d;if(m<=0&&d-h>=0&&f-g>=0)return Ou.subVectors(r,s),a=(d-h)/(d-h+(f-g)),i.copy(s).addScaledVector(Ou,a);let p=1/(m+y+u);return o=y*p,a=u*p,i.copy(n).addScaledVector(ks,o).addScaledVector(Fs,a)}equals(e){return e.a.equals(this.a)&&e.b.equals(this.b)&&e.c.equals(this.c)}},Vn=class{constructor(e=new P(1/0,1/0,1/0),i=new P(-1/0,-1/0,-1/0)){this.isBox3=!0,this.min=e,this.max=i}set(e,i){return this.min.copy(e),this.max.copy(i),this}setFromArray(e){this.makeEmpty();for(let i=0,n=e.length;i<n;i+=3)this.expandByPoint(Yi.fromArray(e,i));return this}setFromBufferAttribute(e){this.makeEmpty();for(let i=0,n=e.count;i<n;i++)this.expandByPoint(Yi.fromBufferAttribute(e,i));return this}setFromPoints(e){this.makeEmpty();for(let i=0,n=e.length;i<n;i++)this.expandByPoint(e[i]);return this}setFromCenterAndSize(e,i){let n=Yi.copy(i).multiplyScalar(.5);return this.min.copy(e).sub(n),this.max.copy(e).add(n),this}setFromObject(e,i=!1){return this.makeEmpty(),this.expandByObject(e,i)}clone(){return new this.constructor().copy(this)}copy(e){return this.min.copy(e.min),this.max.copy(e.max),this}makeEmpty(){return this.min.x=this.min.y=this.min.z=1/0,this.max.x=this.max.y=this.max.z=-1/0,this}isEmpty(){return this.max.x<this.min.x||this.max.y<this.min.y||this.max.z<this.min.z}getCenter(e){return this.isEmpty()?e.set(0,0,0):e.addVectors(this.min,this.max).multiplyScalar(.5)}getSize(e){return this.isEmpty()?e.set(0,0,0):e.subVectors(this.max,this.min)}expandByPoint(e){return this.min.min(e),this.max.max(e),this}expandByVector(e){return this.min.sub(e),this.max.add(e),this}expandByScalar(e){return this.min.addScalar(-e),this.max.addScalar(e),this}expandByObject(e,i=!1){e.updateWorldMatrix(!1,!1);let n=e.geometry;if(n!==void 0){let r=n.getAttribute("position");if(i===!0&&r!==void 0&&e.isInstancedMesh!==!0&&e.isBatchedMesh!==!0)for(let o=0,a=r.count;o<a;o++)e.isMesh===!0?e.getVertexPosition(o,Yi):Yi.fromBufferAttribute(r,o),Yi.applyMatrix4(e.matrixWorld),this.expandByPoint(Yi);else e.boundingBox!==void 0?(e.boundingBox===null&&e.computeBoundingBox(),No.copy(e.boundingBox)):(n.boundingBox===null&&n.computeBoundingBox(),No.copy(n.boundingBox)),No.applyMatrix4(e.matrixWorld),this.union(No)}let s=e.children;for(let r=0,o=s.length;r<o;r++)this.expandByObject(s[r],i);return this}containsPoint(e){return e.x>=this.min.x&&e.x<=this.max.x&&e.y>=this.min.y&&e.y<=this.max.y&&e.z>=this.min.z&&e.z<=this.max.z}containsBox(e){return this.min.x<=e.min.x&&e.max.x<=this.max.x&&this.min.y<=e.min.y&&e.max.y<=this.max.y&&this.min.z<=e.min.z&&e.max.z<=this.max.z}getParameter(e,i){return i.set((e.x-this.min.x)/(this.max.x-this.min.x),(e.y-this.min.y)/(this.max.y-this.min.y),(e.z-this.min.z)/(this.max.z-this.min.z))}intersectsBox(e){return e.max.x>=this.min.x&&e.min.x<=this.max.x&&e.max.y>=this.min.y&&e.min.y<=this.max.y&&e.max.z>=this.min.z&&e.min.z<=this.max.z}intersectsSphere(e){return this.clampPoint(e.center,Yi),Yi.distanceToSquared(e.center)<=e.radius*e.radius}intersectsPlane(e){let i,n;return e.normal.x>0?(i=e.normal.x*this.min.x,n=e.normal.x*this.max.x):(i=e.normal.x*this.max.x,n=e.normal.x*this.min.x),e.normal.y>0?(i+=e.normal.y*this.min.y,n+=e.normal.y*this.max.y):(i+=e.normal.y*this.max.y,n+=e.normal.y*this.min.y),e.normal.z>0?(i+=e.normal.z*this.min.z,n+=e.normal.z*this.max.z):(i+=e.normal.z*this.max.z,n+=e.normal.z*this.min.z),i<=-e.constant&&n>=-e.constant}intersectsTriangle(e){if(this.isEmpty())return!1;this.getCenter(Cr),ko.subVectors(this.max,Cr),zs.subVectors(e.a,Cr),Os.subVectors(e.b,Cr),Bs.subVectors(e.c,Cr),Fn.subVectors(Os,zs),zn.subVectors(Bs,Os),gs.subVectors(zs,Bs);let i=[0,-Fn.z,Fn.y,0,-zn.z,zn.y,0,-gs.z,gs.y,Fn.z,0,-Fn.x,zn.z,0,-zn.x,gs.z,0,-gs.x,-Fn.y,Fn.x,0,-zn.y,zn.x,0,-gs.y,gs.x,0];return!lc(i,zs,Os,Bs,ko)||(i=[1,0,0,0,1,0,0,0,1],!lc(i,zs,Os,Bs,ko))?!1:(Fo.crossVectors(Fn,zn),i=[Fo.x,Fo.y,Fo.z],lc(i,zs,Os,Bs,ko))}clampPoint(e,i){return i.copy(e).clamp(this.min,this.max)}distanceToPoint(e){return this.clampPoint(e,Yi).distanceTo(e)}getBoundingSphere(e){return this.isEmpty()?e.makeEmpty():(this.getCenter(e.center),e.radius=this.getSize(Yi).length()*.5),e}intersect(e){return this.min.max(e.min),this.max.min(e.max),this.isEmpty()&&this.makeEmpty(),this}union(e){return this.min.min(e.min),this.max.max(e.max),this}applyMatrix4(e){return this.isEmpty()?this:(pn[0].set(this.min.x,this.min.y,this.min.z).applyMatrix4(e),pn[1].set(this.min.x,this.min.y,this.max.z).applyMatrix4(e),pn[2].set(this.min.x,this.max.y,this.min.z).applyMatrix4(e),pn[3].set(this.min.x,this.max.y,this.max.z).applyMatrix4(e),pn[4].set(this.max.x,this.min.y,this.min.z).applyMatrix4(e),pn[5].set(this.max.x,this.min.y,this.max.z).applyMatrix4(e),pn[6].set(this.max.x,this.max.y,this.min.z).applyMatrix4(e),pn[7].set(this.max.x,this.max.y,this.max.z).applyMatrix4(e),this.setFromPoints(pn),this)}translate(e){return this.min.add(e),this.max.add(e),this}equals(e){return e.min.equals(this.min)&&e.max.equals(this.max)}toJSON(){return{min:this.min.toArray(),max:this.max.toArray()}}fromJSON(e){return this.min.fromArray(e.min),this.max.fromArray(e.max),this}},pn=[new P,new P,new P,new P,new P,new P,new P,new P],Yi=new P,No=new Vn,zs=new P,Os=new P,Bs=new P,Fn=new P,zn=new P,gs=new P,Cr=new P,ko=new P,Fo=new P,vs=new P;function lc(t,e,i,n,s){for(let r=0,o=t.length-3;r<=o;r+=3){vs.fromArray(t,r);let a=s.x*Math.abs(vs.x)+s.y*Math.abs(vs.y)+s.z*Math.abs(vs.z),l=e.dot(vs),c=i.dot(vs),h=n.dot(vs);if(Math.max(-Math.max(l,c,h),Math.min(l,c,h))>a)return!1}return!0}var Ut=new P,zo=new oe,V0=0,Ve=class extends Zi{constructor(e,i,n=!1){if(super(),Array.isArray(e))throw new TypeError("THREE.BufferAttribute: array should be a Typed Array.");this.isBufferAttribute=!0,Object.defineProperty(this,"id",{value:V0++}),this.name="",this.array=e,this.itemSize=i,this.count=e!==void 0?e.length/i:0,this.normalized=n,this.usage=Ud,this.updateRanges=[],this.gpuType=$i,this.version=0,this._normalizationScale=e!==void 0?Zc(e):void 0}onUploadCallback(){}set needsUpdate(e){e===!0&&this.version++}setUsage(e){return this.usage=e,this}addUpdateRange(e,i){this.updateRanges.push({start:e,count:i})}clearUpdateRanges(){this.updateRanges.length=0}copy(e){return this.name=e.name,this.array=new e.array.constructor(e.array),this.itemSize=e.itemSize,this.count=e.count,this.normalized=e.normalized,this.usage=e.usage,this.gpuType=e.gpuType,this._normalizationScale=e._normalizationScale,this}copyAt(e,i,n){e*=this.itemSize,n*=i.itemSize;for(let s=0,r=this.itemSize;s<r;s++)this.array[e+s]=i.array[n+s];return this}copyArray(e){return this.array.set(e),this}applyMatrix3(e){if(this.itemSize===2)for(let i=0,n=this.count;i<n;i++)zo.fromBufferAttribute(this,i),zo.applyMatrix3(e),this.setXY(i,zo.x,zo.y);else if(this.itemSize===3)for(let i=0,n=this.count;i<n;i++)Ut.fromBufferAttribute(this,i),Ut.applyMatrix3(e),this.setXYZ(i,Ut.x,Ut.y,Ut.z);return this}applyMatrix4(e){for(let i=0,n=this.count;i<n;i++)Ut.fromBufferAttribute(this,i),Ut.applyMatrix4(e),this.setXYZ(i,Ut.x,Ut.y,Ut.z);return this}applyNormalMatrix(e){for(let i=0,n=this.count;i<n;i++)Ut.fromBufferAttribute(this,i),Ut.applyNormalMatrix(e),this.setXYZ(i,Ut.x,Ut.y,Ut.z);return this}transformDirection(e){for(let i=0,n=this.count;i<n;i++)Ut.fromBufferAttribute(this,i),Ut.transformDirection(e),this.setXYZ(i,Ut.x,Ut.y,Ut.z);return this}set(e,i=0){return this.array.set(e,i),this}getComponent(e,i){let n=this.array[e*this.itemSize+i];return this.normalized&&(n=this._denormalize(n)),n}setComponent(e,i,n){return this.normalized&&(n=this._normalize(n)),this.array[e*this.itemSize+i]=n,this}getX(e){let i=this.array[e*this.itemSize];return this.normalized&&(i=this._denormalize(i)),i}setX(e,i){return this.normalized&&(i=this._normalize(i)),this.array[e*this.itemSize]=i,this}getY(e){let i=this.array[e*this.itemSize+1];return this.normalized&&(i=this._denormalize(i)),i}setY(e,i){return this.normalized&&(i=this._normalize(i)),this.array[e*this.itemSize+1]=i,this}getZ(e){let i=this.array[e*this.itemSize+2];return this.normalized&&(i=this._denormalize(i)),i}setZ(e,i){return this.normalized&&(i=this._normalize(i)),this.array[e*this.itemSize+2]=i,this}getW(e){let i=this.array[e*this.itemSize+3];return this.normalized&&(i=this._denormalize(i)),i}setW(e,i){return this.normalized&&(i=this._normalize(i)),this.array[e*this.itemSize+3]=i,this}setXY(e,i,n){return e*=this.itemSize,this.normalized&&(i=this._normalize(i),n=this._normalize(n)),this.array[e+0]=i,this.array[e+1]=n,this}setXYZ(e,i,n,s){return e*=this.itemSize,this.normalized&&(i=this._normalize(i),n=this._normalize(n),s=this._normalize(s)),this.array[e+0]=i,this.array[e+1]=n,this.array[e+2]=s,this}setXYZW(e,i,n,s,r){return e*=this.itemSize,this.normalized&&(i=this._normalize(i),n=this._normalize(n),s=this._normalize(s),r=this._normalize(r)),this.array[e+0]=i,this.array[e+1]=n,this.array[e+2]=s,this.array[e+3]=r,this}onUpload(e){return this.onUploadCallback=e,this}clone(){return new this.constructor(this.array,this.itemSize).copy(this)}toJSON(){let e={itemSize:this.itemSize,type:this.array.constructor.name,array:Array.from(this.array),normalized:this.normalized};return e.name=this.name,e.usage=this.usage,e.gpuType=this.gpuType,e}dispose(){this.dispatchEvent({type:"dispose"})}_denormalize(e){let i=this._normalizationScale;return i!==void 0?Math.max(e/i,-1):Od(e,this.array)}_normalize(e){let i=this._normalizationScale;return i!==void 0?Math.round(e*i):Bd(e,this.array)}};var Or=class extends Ve{constructor(e,i,n){super(new Uint16Array(e),i,n)}};var Br=class extends Ve{constructor(e,i,n){super(new Uint32Array(e),i,n)}};var Ke=class extends Ve{constructor(e,i,n){super(new Float32Array(e),i,n)}},G0=new Vn,Pr=new P,cc=new P,Gn=class{constructor(e=new P,i=-1){this.isSphere=!0,this.center=e,this.radius=i}set(e,i){return this.center.copy(e),this.radius=i,this}setFromPoints(e,i){let n=this.center;i!==void 0?n.copy(i):G0.setFromPoints(e).getCenter(n);let s=0;for(let r=0,o=e.length;r<o;r++)s=Math.max(s,n.distanceToSquared(e[r]));return this.radius=Math.sqrt(s),this}copy(e){return this.center.copy(e.center),this.radius=e.radius,this}isEmpty(){return this.radius<0}makeEmpty(){return this.center.set(0,0,0),this.radius=-1,this}containsPoint(e){return e.distanceToSquared(this.center)<=this.radius*this.radius}distanceToPoint(e){return e.distanceTo(this.center)-this.radius}intersectsSphere(e){let i=this.radius+e.radius;return e.center.distanceToSquared(this.center)<=i*i}intersectsBox(e){return e.intersectsSphere(this)}intersectsPlane(e){return Math.abs(e.distanceToPoint(this.center))<=this.radius}clampPoint(e,i){let n=this.center.distanceToSquared(e);return i.copy(e),n>this.radius*this.radius&&(i.sub(this.center).normalize(),i.multiplyScalar(this.radius).add(this.center)),i}getBoundingBox(e){return this.isEmpty()?(e.makeEmpty(),e):(e.set(this.center,this.center),e.expandByScalar(this.radius),e)}applyMatrix4(e){return this.center.applyMatrix4(e),this.radius=this.radius*e.getMaxScaleOnAxis(),this}translate(e){return this.center.add(e),this}expandByPoint(e){if(this.isEmpty())return this.center.copy(e),this.radius=0,this;Pr.subVectors(e,this.center);let i=Pr.lengthSq();if(i>this.radius*this.radius){let n=Math.sqrt(i),s=(n-this.radius)*.5;this.center.addScaledVector(Pr,s/n),this.radius+=s}return this}union(e){return e.isEmpty()?this:this.isEmpty()?(this.copy(e),this):(this.center.equals(e.center)===!0?this.radius=Math.max(this.radius,e.radius):(cc.subVectors(e.center,this.center).setLength(e.radius),this.expandByPoint(Pr.copy(e.center).add(cc)),this.expandByPoint(Pr.copy(e.center).sub(cc))),this)}equals(e){return e.center.equals(this.center)&&e.radius===this.radius}clone(){return new this.constructor().copy(this)}toJSON(){return{radius:this.radius,center:this.center.toArray()}}fromJSON(e){return this.radius=e.radius,this.center.fromArray(e.center),this}},W0=0,Hi=new at,hc=new Qt,Hs=new P,Li=new Vn,Ir=new Vn,qt=new P,ft=class t extends Zi{constructor(){super(),this.isBufferGeometry=!0,Object.defineProperty(this,"id",{value:W0++}),this.uuid=mr(),this.name="",this.type="BufferGeometry",this.index=null,this.indirect=null,this.indirectOffset=0,this.attributes={},this.morphAttributes={},this.morphTargetsRelative=!1,this.groups=[],this.boundingBox=null,this.boundingSphere=null,this.drawRange={start:0,count:1/0},this.userData={},this._transformed=!1}getIndex(){return this.index}setIndex(e){return Array.isArray(e)?this.index=new(m0(e)?Br:Or)(e,1):this.index=e,this}setIndirect(e,i=0){return this.indirect=e,this.indirectOffset=i,this}getIndirect(){return this.indirect}getAttribute(e){return this.attributes[e]}setAttribute(e,i){return this.attributes[e]=i,this}deleteAttribute(e){return delete this.attributes[e],this}hasAttribute(e){return this.attributes[e]!==void 0}addGroup(e,i,n=0){this.groups.push({start:e,count:i,materialIndex:n})}clearGroups(){this.groups=[]}setDrawRange(e,i){this.drawRange.start=e,this.drawRange.count=i}applyMatrix4(e){let i=this.attributes.position;i!==void 0&&(i.applyMatrix4(e),i.needsUpdate=!0);let n=this.attributes.normal;if(n!==void 0){let r=new Oe().getNormalMatrix(e);n.applyNormalMatrix(r),n.needsUpdate=!0}let s=this.attributes.tangent;return s!==void 0&&(s.transformDirection(e),s.needsUpdate=!0),this.boundingBox!==null&&this.computeBoundingBox(),this.boundingSphere!==null&&this.computeBoundingSphere(),this._transformed=!0,this}applyQuaternion(e){return Hi.makeRotationFromQuaternion(e),this.applyMatrix4(Hi),this}rotateX(e){return Hi.makeRotationX(e),this.applyMatrix4(Hi),this}rotateY(e){return Hi.makeRotationY(e),this.applyMatrix4(Hi),this}rotateZ(e){return Hi.makeRotationZ(e),this.applyMatrix4(Hi),this}translate(e,i,n){return Hi.makeTranslation(e,i,n),this.applyMatrix4(Hi),this}scale(e,i,n){return Hi.makeScale(e,i,n),this.applyMatrix4(Hi),this}lookAt(e){return hc.lookAt(e),hc.updateMatrix(),this.applyMatrix4(hc.matrix),this}center(){return this.computeBoundingBox(),this.boundingBox.getCenter(Hs).negate(),this.translate(Hs.x,Hs.y,Hs.z),this}setFromPoints(e){let i=this.getAttribute("position");if(i===void 0){let n=[];for(let s=0,r=e.length;s<r;s++){let o=e[s];n.push(o.x,o.y,o.z||0)}this.setAttribute("position",new Ke(n,3))}else{let n=Math.min(e.length,i.count);for(let s=0;s<n;s++){let r=e[s];i.setXYZ(s,r.x,r.y,r.z||0)}e.length>i.count&&Ne("BufferGeometry: Buffer size too small for points data. Use .dispose() and create a new geometry."),i.needsUpdate=!0}return this}computeBoundingBox(){this.boundingBox===null&&(this.boundingBox=new Vn);let e=this.attributes.position,i=this.morphAttributes.position;if(e&&e.isGLBufferAttribute){Fe("BufferGeometry.computeBoundingBox(): GLBufferAttribute requires a manual bounding box.",this),this.boundingBox.set(new P(-1/0,-1/0,-1/0),new P(1/0,1/0,1/0));return}if(e!==void 0){if(this.boundingBox.setFromBufferAttribute(e),i)for(let n=0,s=i.length;n<s;n++){let r=i[n];Li.setFromBufferAttribute(r),this.morphTargetsRelative?(qt.addVectors(this.boundingBox.min,Li.min),this.boundingBox.expandByPoint(qt),qt.addVectors(this.boundingBox.max,Li.max),this.boundingBox.expandByPoint(qt)):(this.boundingBox.expandByPoint(Li.min),this.boundingBox.expandByPoint(Li.max))}}else this.boundingBox.makeEmpty();(isNaN(this.boundingBox.min.x)||isNaN(this.boundingBox.min.y)||isNaN(this.boundingBox.min.z))&&Fe('BufferGeometry.computeBoundingBox(): Computed min/max have NaN values. The "position" attribute is likely to have NaN values.',this)}computeBoundingSphere(){this.boundingSphere===null&&(this.boundingSphere=new Gn);let e=this.attributes.position,i=this.morphAttributes.position;if(e&&e.isGLBufferAttribute){Fe("BufferGeometry.computeBoundingSphere(): GLBufferAttribute requires a manual bounding sphere.",this),this.boundingSphere.set(new P,1/0);return}if(e){let n=this.boundingSphere.center;if(Li.setFromBufferAttribute(e),i)for(let r=0,o=i.length;r<o;r++){let a=i[r];Ir.setFromBufferAttribute(a),this.morphTargetsRelative?(qt.addVectors(Li.min,Ir.min),Li.expandByPoint(qt),qt.addVectors(Li.max,Ir.max),Li.expandByPoint(qt)):(Li.expandByPoint(Ir.min),Li.expandByPoint(Ir.max))}Li.getCenter(n);let s=0;for(let r=0,o=e.count;r<o;r++)qt.fromBufferAttribute(e,r),s=Math.max(s,n.distanceToSquared(qt));if(i)for(let r=0,o=i.length;r<o;r++){let a=i[r],l=this.morphTargetsRelative;for(let c=0,h=a.count;c<h;c++)qt.fromBufferAttribute(a,c),l&&(Hs.fromBufferAttribute(e,c),qt.add(Hs)),s=Math.max(s,n.distanceToSquared(qt))}this.boundingSphere.radius=Math.sqrt(s),isNaN(this.boundingSphere.radius)&&Fe('BufferGeometry.computeBoundingSphere(): Computed radius is NaN. The "position" attribute is likely to have NaN values.',this)}}computeTangents(){let e=this.index,i=this.attributes;if(e===null||i.position===void 0||i.normal===void 0||i.uv===void 0){Fe("BufferGeometry: .computeTangents() failed. Missing required attributes (index, position, normal or uv)");return}let n=i.position,s=i.normal,r=i.uv,o=this.getAttribute("tangent");(o===void 0||o.count!==n.count)&&(o=new Ve(new Float32Array(4*n.count),4),this.setAttribute("tangent",o));let a=[],l=[],c=new Uint8Array(n.count);for(let I=0;I<n.count;I++)a[I]=new P,l[I]=new P;let h=new P,d=new P,u=new P,f=new oe,g=new oe,y=new oe,m=new P,p=new P;function x(I,C,U){c[I]=c[C]=c[U]=1,h.fromBufferAttribute(n,I),d.fromBufferAttribute(n,C),u.fromBufferAttribute(n,U),f.fromBufferAttribute(r,I),g.fromBufferAttribute(r,C),y.fromBufferAttribute(r,U),d.sub(h),u.sub(h),g.sub(f),y.sub(f);let k=1/(g.x*y.y-y.x*g.y);isFinite(k)&&(m.copy(d).multiplyScalar(y.y).addScaledVector(u,-g.y).multiplyScalar(k),p.copy(u).multiplyScalar(g.x).addScaledVector(d,-y.x).multiplyScalar(k),a[I].add(m),a[C].add(m),a[U].add(m),l[I].add(p),l[C].add(p),l[U].add(p))}let E=this.groups;E.length===0&&(E=[{start:0,count:e.count}]);for(let I=0,C=E.length;I<C;++I){let U=E[I],k=U.start,O=U.count;for(let R=k,F=k+O;R<F;R+=3)x(e.getX(R+0),e.getX(R+1),e.getX(R+2))}let _=new P,T=new P,w=new P,v=new P;function S(I){w.fromBufferAttribute(s,I),v.copy(w);let C=a[I];_.copy(C),_.sub(w.multiplyScalar(w.dot(C))).normalize(),T.crossVectors(v,C);let k=T.dot(l[I])<0?-1:1;o.setXYZW(I,_.x,_.y,_.z,k)}for(let I=0,C=n.count;I<C;++I)c[I]&&S(I);this._transformed=!0}computeVertexNormals(){let e=this.index,i=this.getAttribute("position");if(i!==void 0){let n=this.getAttribute("normal");if(n===void 0||n.count!==i.count)n=new Ve(new Float32Array(i.count*3),3),this.setAttribute("normal",n);else for(let u=0,f=n.count;u<f;u++)n.setXYZ(u,0,0,0);let s=new P,r=new P,o=new P,a=new P,l=new P,c=new P,h=new P,d=new P;if(e)for(let u=0,f=e.count;u<f;u+=3){let g=e.getX(u+0),y=e.getX(u+1),m=e.getX(u+2);s.fromBufferAttribute(i,g),r.fromBufferAttribute(i,y),o.fromBufferAttribute(i,m),h.subVectors(o,r),d.subVectors(s,r),h.cross(d),a.fromBufferAttribute(n,g),l.fromBufferAttribute(n,y),c.fromBufferAttribute(n,m),a.add(h),l.add(h),c.add(h),n.setXYZ(g,a.x,a.y,a.z),n.setXYZ(y,l.x,l.y,l.z),n.setXYZ(m,c.x,c.y,c.z)}else for(let u=0,f=i.count;u<f;u+=3)s.fromBufferAttribute(i,u+0),r.fromBufferAttribute(i,u+1),o.fromBufferAttribute(i,u+2),h.subVectors(o,r),d.subVectors(s,r),h.cross(d),n.setXYZ(u+0,h.x,h.y,h.z),n.setXYZ(u+1,h.x,h.y,h.z),n.setXYZ(u+2,h.x,h.y,h.z);this.normalizeNormals(),n.needsUpdate=!0}}normalizeNormals(){let e=this.attributes.normal;for(let i=0,n=e.count;i<n;i++)qt.fromBufferAttribute(e,i),qt.normalize(),e.setXYZ(i,qt.x,qt.y,qt.z)}toNonIndexed(){function e(a,l){let c=a.array,h=a.itemSize,d=a.normalized,u=new c.constructor(l.length*h),f=0,g=0;for(let y=0,m=l.length;y<m;y++){a.isInterleavedBufferAttribute?f=l[y]*a.data.stride+a.offset:f=l[y]*h;for(let p=0;p<h;p++)u[g++]=c[f++]}return new Ve(u,h,d)}if(this.index===null)return Ne("BufferGeometry.toNonIndexed(): BufferGeometry is already non-indexed."),this;let i=new t,n=this.index.array,s=this.attributes;for(let a in s){let l=s[a],c=e(l,n);i.setAttribute(a,c)}let r=this.morphAttributes;for(let a in r){let l=[],c=r[a];for(let h=0,d=c.length;h<d;h++){let u=c[h],f=e(u,n);l.push(f)}i.morphAttributes[a]=l}i.morphTargetsRelative=this.morphTargetsRelative;let o=this.groups;for(let a=0,l=o.length;a<l;a++){let c=o[a];i.addGroup(c.start,c.count,c.materialIndex)}return i}toJSON(){let e={metadata:{version:4.7,type:"BufferGeometry",generator:"BufferGeometry.toJSON"}};if(e.uuid=this.uuid,e.type=this.parameters!==void 0&&this._transformed===!0?"BufferGeometry":this.type,e.name=this.name,Object.keys(this.userData).length>0&&(e.userData=this.userData),this.parameters!==void 0&&this._transformed!==!0){let l=this.parameters;for(let c in l)l[c]!==void 0&&(e[c]=l[c]);return e}e.data={attributes:{}};let i=this.index;i!==null&&(e.data.index={type:i.array.constructor.name,array:Array.prototype.slice.call(i.array)});let n=this.attributes;for(let l in n){let c=n[l];e.data.attributes[l]=c.toJSON(e.data)}let s={},r=!1;for(let l in this.morphAttributes){let c=this.morphAttributes[l],h=[];for(let d=0,u=c.length;d<u;d++){let f=c[d];h.push(f.toJSON(e.data))}h.length>0&&(s[l]=h,r=!0)}r&&(e.data.morphAttributes=s,e.data.morphTargetsRelative=this.morphTargetsRelative);let o=this.groups;o.length>0&&(e.data.groups=JSON.parse(JSON.stringify(o)));let a=this.boundingSphere;return a!==null&&(e.data.boundingSphere=a.toJSON()),e}clone(){return new this.constructor().copy(this)}copy(e){this.index=null,this.attributes={},this.morphAttributes={},this.groups=[],this.boundingBox=null,this.boundingSphere=null;let i={};this.name=e.name;let n=e.index;n!==null&&this.setIndex(n.clone());let s=e.attributes;for(let c in s){let h=s[c];this.setAttribute(c,h.clone(i))}let r=e.morphAttributes;for(let c in r){let h=[],d=r[c];for(let u=0,f=d.length;u<f;u++)h.push(d[u].clone(i));this.morphAttributes[c]=h}this.morphTargetsRelative=e.morphTargetsRelative;let o=e.groups;for(let c=0,h=o.length;c<h;c++){let d=o[c];this.addGroup(d.start,d.count,d.materialIndex)}let a=e.boundingBox;a!==null&&(this.boundingBox=a.clone());let l=e.boundingSphere;return l!==null&&(this.boundingSphere=l.clone()),this.drawRange.start=e.drawRange.start,this.drawRange.count=e.drawRange.count,this.userData=e.userData,this._transformed=e._transformed,this}dispose(){this.dispatchEvent({type:"dispose"})}};var uc=new P,X0=new P,q0=new Oe,gi=class{constructor(e=new P(1,0,0),i=0){this.isPlane=!0,this.normal=e,this.constant=i}set(e,i){return this.normal.copy(e),this.constant=i,this}setComponents(e,i,n,s){return this.normal.set(e,i,n),this.constant=s,this}setFromNormalAndCoplanarPoint(e,i){return this.normal.copy(e),this.constant=-i.dot(this.normal),this}setFromCoplanarPoints(e,i,n){let s=uc.subVectors(n,i).cross(X0.subVectors(e,i)).normalize();return this.setFromNormalAndCoplanarPoint(s,e),this}copy(e){return this.normal.copy(e.normal),this.constant=e.constant,this}normalize(){let e=1/this.normal.length();return this.normal.multiplyScalar(e),this.constant*=e,this}negate(){return this.constant*=-1,this.normal.negate(),this}distanceToPoint(e){return this.normal.dot(e)+this.constant}distanceToSphere(e){return this.distanceToPoint(e.center)-e.radius}projectPoint(e,i){return i.copy(e).addScaledVector(this.normal,-this.distanceToPoint(e))}intersectLine(e,i,n=!0){let s=e.delta(uc),r=this.normal.dot(s);if(r===0)return this.distanceToPoint(e.start)===0?i.copy(e.start):null;let o=-(e.start.dot(this.normal)+this.constant)/r;return n===!0&&(o<0||o>1)?null:i.copy(e.start).addScaledVector(s,o)}intersectsLine(e){let i=this.distanceToPoint(e.start),n=this.distanceToPoint(e.end);return i<0&&n>0||n<0&&i>0}intersectsBox(e){return e.intersectsPlane(this)}intersectsSphere(e){return e.intersectsPlane(this)}coplanarPoint(e){return e.copy(this.normal).multiplyScalar(-this.constant)}applyMatrix4(e,i){let n=i||q0.getNormalMatrix(e),s=this.coplanarPoint(uc).applyMatrix4(e),r=this.normal.applyMatrix3(n).normalize();return this.constant=-s.dot(r),this}translate(e){return this.constant-=e.dot(this.normal),this}equals(e){return e.normal.equals(this.normal)&&e.constant===this.constant}clone(){return new this.constructor().copy(this)}toJSON(){return{normal:this.normal.toArray(),constant:this.constant}}fromJSON(e){return this.normal.fromArray(e.normal),this.constant=e.constant,this}},Y0=0,bn=class extends Zi{constructor(){super(),this.isMaterial=!0,Object.defineProperty(this,"id",{value:Y0++}),this.uuid=mr(),this.name="",this.type="Material",this.blending=ur,this.side=sn,this.vertexColors=!1,this.opacity=1,this.transparent=!1,this.alphaHash=!1,this.blendSrc=Pc,this.blendDst=Ic,this.blendEquation=ws,this.blendSrcAlpha=null,this.blendDstAlpha=null,this.blendEquationAlpha=null,this.blendColor=new L(0,0,0),this.blendAlpha=0,this.depthFunc=Ys,this.depthTest=!0,this.depthWrite=!0,this.stencilWriteMask=255,this.stencilFunc=vo,this.stencilRef=0,this.stencilFuncMask=255,this.stencilFail=vn,this.stencilZFail=vn,this.stencilZPass=vn,this.stencilWrite=!1,this.clippingPlanes=null,this.clipIntersection=!1,this.clipShadows=!1,this.shadowSide=null,this.colorWrite=!0,this.precision=null,this.polygonOffset=!1,this.polygonOffsetFactor=0,this.polygonOffsetUnits=0,this.dithering=!1,this.alphaToCoverage=!1,this.premultipliedAlpha=!1,this.forceSinglePass=!1,this.allowOverride=!0,this.visible=!0,this.toneMapped=!0,this.userData={},this.version=0,this._alphaTest=0}get alphaTest(){return this._alphaTest}set alphaTest(e){this._alphaTest>0!=e>0&&this.version++,this._alphaTest=e}onBeforeRender(){}onBeforeCompile(){}customProgramCacheKey(){return this.onBeforeCompile.toString()}setValues(e){if(e!==void 0)for(let i in e){let n=e[i];if(n===void 0){Ne(`Material: parameter '${i}' has value of undefined.`);continue}let s=this[i];if(s===void 0){Ne(`Material: '${i}' is not a property of THREE.${this.type}.`);continue}s&&s.isColor?s.set(n):s&&s.isVector2&&n&&n.isVector2||s&&s.isEuler&&n&&n.isEuler||s&&s.isVector3&&n&&n.isVector3?s.copy(n):this[i]=n}}toJSON(e){let i=e===void 0||typeof e=="string";i&&(e={textures:{},images:{}});let n={metadata:{version:4.7,type:"Material",generator:"Material.toJSON"}};n.uuid=this.uuid,n.type=this.type,n.blending=this.blending,n.side=this.side,n.shadowSide=this.shadowSide,n.vertexColors=this.vertexColors,n.opacity=this.opacity,n.transparent=this.transparent,n.blendSrc=this.blendSrc,n.blendDst=this.blendDst,n.blendEquation=this.blendEquation,n.blendSrcAlpha=this.blendSrcAlpha,n.blendDstAlpha=this.blendDstAlpha,n.blendEquationAlpha=this.blendEquationAlpha,n.blendColor=this.blendColor.getHex(),n.blendAlpha=this.blendAlpha,n.depthFunc=this.depthFunc,n.depthTest=this.depthTest,n.depthWrite=this.depthWrite,n.colorWrite=this.colorWrite,n.clipIntersection=this.clipIntersection,n.clipShadows=this.clipShadows,n.stencilWriteMask=this.stencilWriteMask,n.stencilFunc=this.stencilFunc,n.stencilRef=this.stencilRef,n.stencilFuncMask=this.stencilFuncMask,n.stencilFail=this.stencilFail,n.stencilZFail=this.stencilZFail,n.stencilZPass=this.stencilZPass,n.stencilWrite=this.stencilWrite,n.polygonOffset=this.polygonOffset,n.polygonOffsetFactor=this.polygonOffsetFactor,n.polygonOffsetUnits=this.polygonOffsetUnits,n.dithering=this.dithering,n.alphaTest=this.alphaTest,n.alphaHash=this.alphaHash,n.alphaToCoverage=this.alphaToCoverage,n.premultipliedAlpha=this.premultipliedAlpha,n.forceSinglePass=this.forceSinglePass,n.allowOverride=this.allowOverride,n.visible=this.visible,n.toneMapped=this.toneMapped,n.name=this.name,this.color&&this.color.isColor&&(n.color=this.color.getHex()),this.roughness!==void 0&&(n.roughness=this.roughness),this.metalness!==void 0&&(n.metalness=this.metalness),this.sheen!==void 0&&(n.sheen=this.sheen),this.sheenColor&&this.sheenColor.isColor&&(n.sheenColor=this.sheenColor.getHex()),this.sheenRoughness!==void 0&&(n.sheenRoughness=this.sheenRoughness),this.emissive&&this.emissive.isColor&&(n.emissive=this.emissive.getHex()),this.emissiveIntensity!==void 0&&(n.emissiveIntensity=this.emissiveIntensity),this.specular&&this.specular.isColor&&(n.specular=this.specular.getHex()),this.specularIntensity!==void 0&&(n.specularIntensity=this.specularIntensity),this.specularColor&&this.specularColor.isColor&&(n.specularColor=this.specularColor.getHex()),this.shininess!==void 0&&(n.shininess=this.shininess),this.clearcoat!==void 0&&(n.clearcoat=this.clearcoat),this.clearcoatRoughness!==void 0&&(n.clearcoatRoughness=this.clearcoatRoughness),this.diffuseRoughness!==void 0&&(n.diffuseRoughness=this.diffuseRoughness),this.diffuseRoughnessMap&&this.diffuseRoughnessMap.isTexture&&(n.diffuseRoughnessMap=this.diffuseRoughnessMap.toJSON(e).uuid),this.clearcoatMap&&this.clearcoatMap.isTexture&&(n.clearcoatMap=this.clearcoatMap.toJSON(e).uuid),this.clearcoatRoughnessMap&&this.clearcoatRoughnessMap.isTexture&&(n.clearcoatRoughnessMap=this.clearcoatRoughnessMap.toJSON(e).uuid),this.clearcoatNormalMap&&this.clearcoatNormalMap.isTexture&&(n.clearcoatNormalMap=this.clearcoatNormalMap.toJSON(e).uuid,n.clearcoatNormalScale=this.clearcoatNormalScale.toArray()),this.sheenColorMap&&this.sheenColorMap.isTexture&&(n.sheenColorMap=this.sheenColorMap.toJSON(e).uuid),this.sheenRoughnessMap&&this.sheenRoughnessMap.isTexture&&(n.sheenRoughnessMap=this.sheenRoughnessMap.toJSON(e).uuid),this.dispersion!==void 0&&(n.dispersion=this.dispersion),this.retroreflectivity!==void 0&&(n.retroreflectivity=this.retroreflectivity),this.iridescence!==void 0&&(n.iridescence=this.iridescence),this.iridescenceIOR!==void 0&&(n.iridescenceIOR=this.iridescenceIOR),this.iridescenceThicknessMinimum!==void 0&&(n.iridescenceThicknessMinimum=this.iridescenceThicknessMinimum),this.iridescenceThicknessMaximum!==void 0&&(n.iridescenceThicknessMaximum=this.iridescenceThicknessMaximum),this.iridescenceMap&&this.iridescenceMap.isTexture&&(n.iridescenceMap=this.iridescenceMap.toJSON(e).uuid),this.iridescenceThicknessMap&&this.iridescenceThicknessMap.isTexture&&(n.iridescenceThicknessMap=this.iridescenceThicknessMap.toJSON(e).uuid),this.anisotropy!==void 0&&(n.anisotropy=this.anisotropy),this.anisotropyRotation!==void 0&&(n.anisotropyRotation=this.anisotropyRotation),this.anisotropyMap&&this.anisotropyMap.isTexture&&(n.anisotropyMap=this.anisotropyMap.toJSON(e).uuid),this.map&&this.map.isTexture&&(n.map=this.map.toJSON(e).uuid),this.matcap&&this.matcap.isTexture&&(n.matcap=this.matcap.toJSON(e).uuid),this.alphaMap&&this.alphaMap.isTexture&&(n.alphaMap=this.alphaMap.toJSON(e).uuid),this.lightMap&&this.lightMap.isTexture&&(n.lightMap=this.lightMap.toJSON(e).uuid,n.lightMapIntensity=this.lightMapIntensity),this.aoMap&&this.aoMap.isTexture&&(n.aoMap=this.aoMap.toJSON(e).uuid,n.aoMapIntensity=this.aoMapIntensity),this.bumpMap&&this.bumpMap.isTexture&&(n.bumpMap=this.bumpMap.toJSON(e).uuid,n.bumpScale=this.bumpScale),this.normalMap&&this.normalMap.isTexture&&(n.normalMap=this.normalMap.toJSON(e).uuid,n.normalMapType=this.normalMapType,n.normalScale=this.normalScale.toArray()),this.displacementMap&&this.displacementMap.isTexture&&(n.displacementMap=this.displacementMap.toJSON(e).uuid,n.displacementScale=this.displacementScale,n.displacementBias=this.displacementBias),this.roughnessMap&&this.roughnessMap.isTexture&&(n.roughnessMap=this.roughnessMap.toJSON(e).uuid),this.metalnessMap&&this.metalnessMap.isTexture&&(n.metalnessMap=this.metalnessMap.toJSON(e).uuid),this.emissiveMap&&this.emissiveMap.isTexture&&(n.emissiveMap=this.emissiveMap.toJSON(e).uuid),this.specularMap&&this.specularMap.isTexture&&(n.specularMap=this.specularMap.toJSON(e).uuid),this.specularIntensityMap&&this.specularIntensityMap.isTexture&&(n.specularIntensityMap=this.specularIntensityMap.toJSON(e).uuid),this.specularColorMap&&this.specularColorMap.isTexture&&(n.specularColorMap=this.specularColorMap.toJSON(e).uuid),this.envMap&&this.envMap.isTexture&&(n.envMap=this.envMap.toJSON(e).uuid,this.combine!==void 0&&(n.combine=this.combine)),this.envMapRotation!==void 0&&(n.envMapRotation=this.envMapRotation.toArray()),this.envMapIntensity!==void 0&&(n.envMapIntensity=this.envMapIntensity),this.reflectivity!==void 0&&(n.reflectivity=this.reflectivity),this.refractionRatio!==void 0&&(n.refractionRatio=this.refractionRatio),this.gradientMap&&this.gradientMap.isTexture&&(n.gradientMap=this.gradientMap.toJSON(e).uuid),this.transmission!==void 0&&(n.transmission=this.transmission),this.transmissionMap&&this.transmissionMap.isTexture&&(n.transmissionMap=this.transmissionMap.toJSON(e).uuid),this.thickness!==void 0&&(n.thickness=this.thickness),this.thicknessMap&&this.thicknessMap.isTexture&&(n.thicknessMap=this.thicknessMap.toJSON(e).uuid),this.attenuationDistance!==void 0&&(n.attenuationDistance=this.attenuationDistance),this.attenuationColor!==void 0&&(n.attenuationColor=this.attenuationColor.getHex()),this.size!==void 0&&(n.size=this.size),this.sizeAttenuation!==void 0&&(n.sizeAttenuation=this.sizeAttenuation),Array.isArray(this.clippingPlanes)&&this.clippingPlanes.length>0&&(n.clippingPlanes=this.clippingPlanes.map(r=>r.toJSON())),this.rotation!==void 0&&(n.rotation=this.rotation),this.depthPacking!==void 0&&(n.depthPacking=this.depthPacking),this.linewidth!==void 0&&(n.linewidth=this.linewidth),this.linecap!==void 0&&(n.linecap=this.linecap),this.linejoin!==void 0&&(n.linejoin=this.linejoin),this.dashSize!==void 0&&(n.dashSize=this.dashSize),this.gapSize!==void 0&&(n.gapSize=this.gapSize),this.scale!==void 0&&(n.scale=this.scale),this.wireframe!==void 0&&(n.wireframe=this.wireframe),this.wireframeLinewidth!==void 0&&(n.wireframeLinewidth=this.wireframeLinewidth),this.wireframeLinecap!==void 0&&(n.wireframeLinecap=this.wireframeLinecap),this.wireframeLinejoin!==void 0&&(n.wireframeLinejoin=this.wireframeLinejoin),this.flatShading!==void 0&&(n.flatShading=this.flatShading),this.fog!==void 0&&(n.fog=this.fog),Object.keys(this.userData).length>0&&(n.userData=this.userData);function s(r){let o=[];for(let a in r){let l=r[a];delete l.metadata,o.push(l)}return o}if(i){let r=s(e.textures),o=s(e.images);r.length>0&&(n.textures=r),o.length>0&&(n.images=o)}return n}fromJSON(e,i){if(e.uuid!==void 0&&(this.uuid=e.uuid),e.name!==void 0&&(this.name=e.name),e.color!==void 0&&this.color!==void 0&&this.color.setHex(e.color),e.roughness!==void 0&&(this.roughness=e.roughness),e.metalness!==void 0&&(this.metalness=e.metalness),e.sheen!==void 0&&(this.sheen=e.sheen),e.sheenColor!==void 0&&(this.sheenColor=new L().setHex(e.sheenColor)),e.sheenRoughness!==void 0&&(this.sheenRoughness=e.sheenRoughness),e.emissive!==void 0&&this.emissive!==void 0&&this.emissive.setHex(e.emissive),e.specular!==void 0&&this.specular!==void 0&&this.specular.setHex(e.specular),e.specularIntensity!==void 0&&(this.specularIntensity=e.specularIntensity),e.specularColor!==void 0&&this.specularColor!==void 0&&this.specularColor.setHex(e.specularColor),e.shininess!==void 0&&(this.shininess=e.shininess),e.clearcoat!==void 0&&(this.clearcoat=e.clearcoat),e.clearcoatRoughness!==void 0&&(this.clearcoatRoughness=e.clearcoatRoughness),e.diffuseRoughness!==void 0&&(this.diffuseRoughness=e.diffuseRoughness),e.dispersion!==void 0&&(this.dispersion=e.dispersion),e.retroreflectivity!==void 0&&(this.retroreflectivity=e.retroreflectivity),e.iridescence!==void 0&&(this.iridescence=e.iridescence),e.iridescenceIOR!==void 0&&(this.iridescenceIOR=e.iridescenceIOR),e.iridescenceThicknessMinimum!==void 0&&(this.iridescenceThicknessMinimum=e.iridescenceThicknessMinimum),e.iridescenceThicknessMaximum!==void 0&&(this.iridescenceThicknessMaximum=e.iridescenceThicknessMaximum),e.iridescenceThicknessRange!==void 0&&(this.iridescenceThicknessMinimum=e.iridescenceThicknessRange[0],this.iridescenceThicknessMaximum=e.iridescenceThicknessRange[1]),e.transmission!==void 0&&(this.transmission=e.transmission),e.thickness!==void 0&&(this.thickness=e.thickness),e.attenuationDistance!==void 0&&(this.attenuationDistance=e.attenuationDistance),e.attenuationColor!==void 0&&this.attenuationColor!==void 0&&this.attenuationColor.setHex(e.attenuationColor),e.anisotropy!==void 0&&(this.anisotropy=e.anisotropy),e.anisotropyRotation!==void 0&&(this.anisotropyRotation=e.anisotropyRotation),e.fog!==void 0&&(this.fog=e.fog),e.flatShading!==void 0&&(this.flatShading=e.flatShading),e.blending!==void 0&&(this.blending=e.blending),e.combine!==void 0&&(this.combine=e.combine),e.side!==void 0&&(this.side=e.side),e.shadowSide!==void 0&&(this.shadowSide=e.shadowSide),e.opacity!==void 0&&(this.opacity=e.opacity),e.transparent!==void 0&&(this.transparent=e.transparent),e.alphaTest!==void 0&&(this.alphaTest=e.alphaTest),e.alphaHash!==void 0&&(this.alphaHash=e.alphaHash),e.depthFunc!==void 0&&(this.depthFunc=e.depthFunc),e.depthTest!==void 0&&(this.depthTest=e.depthTest),e.depthWrite!==void 0&&(this.depthWrite=e.depthWrite),e.colorWrite!==void 0&&(this.colorWrite=e.colorWrite),e.clippingPlanes!==void 0&&(this.clippingPlanes=e.clippingPlanes.map(n=>new gi().fromJSON(n))),e.clipIntersection!==void 0&&(this.clipIntersection=e.clipIntersection),e.clipShadows!==void 0&&(this.clipShadows=e.clipShadows),e.depthPacking!==void 0&&(this.depthPacking=e.depthPacking),e.blendSrc!==void 0&&(this.blendSrc=e.blendSrc),e.blendDst!==void 0&&(this.blendDst=e.blendDst),e.blendEquation!==void 0&&(this.blendEquation=e.blendEquation),e.blendSrcAlpha!==void 0&&(this.blendSrcAlpha=e.blendSrcAlpha),e.blendDstAlpha!==void 0&&(this.blendDstAlpha=e.blendDstAlpha),e.blendEquationAlpha!==void 0&&(this.blendEquationAlpha=e.blendEquationAlpha),e.blendColor!==void 0&&this.blendColor!==void 0&&this.blendColor.setHex(e.blendColor),e.blendAlpha!==void 0&&(this.blendAlpha=e.blendAlpha),e.stencilWriteMask!==void 0&&(this.stencilWriteMask=e.stencilWriteMask),e.stencilFunc!==void 0&&(this.stencilFunc=e.stencilFunc),e.stencilRef!==void 0&&(this.stencilRef=e.stencilRef),e.stencilFuncMask!==void 0&&(this.stencilFuncMask=e.stencilFuncMask),e.stencilFail!==void 0&&(this.stencilFail=e.stencilFail),e.stencilZFail!==void 0&&(this.stencilZFail=e.stencilZFail),e.stencilZPass!==void 0&&(this.stencilZPass=e.stencilZPass),e.stencilWrite!==void 0&&(this.stencilWrite=e.stencilWrite),e.wireframe!==void 0&&(this.wireframe=e.wireframe),e.wireframeLinewidth!==void 0&&(this.wireframeLinewidth=e.wireframeLinewidth),e.wireframeLinecap!==void 0&&(this.wireframeLinecap=e.wireframeLinecap),e.wireframeLinejoin!==void 0&&(this.wireframeLinejoin=e.wireframeLinejoin),e.rotation!==void 0&&(this.rotation=e.rotation),e.linewidth!==void 0&&(this.linewidth=e.linewidth),e.linecap!==void 0&&(this.linecap=e.linecap),e.linejoin!==void 0&&(this.linejoin=e.linejoin),e.dashSize!==void 0&&(this.dashSize=e.dashSize),e.gapSize!==void 0&&(this.gapSize=e.gapSize),e.scale!==void 0&&(this.scale=e.scale),e.polygonOffset!==void 0&&(this.polygonOffset=e.polygonOffset),e.polygonOffsetFactor!==void 0&&(this.polygonOffsetFactor=e.polygonOffsetFactor),e.polygonOffsetUnits!==void 0&&(this.polygonOffsetUnits=e.polygonOffsetUnits),e.dithering!==void 0&&(this.dithering=e.dithering),e.alphaToCoverage!==void 0&&(this.alphaToCoverage=e.alphaToCoverage),e.premultipliedAlpha!==void 0&&(this.premultipliedAlpha=e.premultipliedAlpha),e.forceSinglePass!==void 0&&(this.forceSinglePass=e.forceSinglePass),e.allowOverride!==void 0&&(this.allowOverride=e.allowOverride),e.visible!==void 0&&(this.visible=e.visible),e.toneMapped!==void 0&&(this.toneMapped=e.toneMapped),e.userData!==void 0&&(this.userData=e.userData),e.vertexColors!==void 0&&(typeof e.vertexColors=="number"?this.vertexColors=e.vertexColors>0:this.vertexColors=e.vertexColors),e.size!==void 0&&(this.size=e.size),e.sizeAttenuation!==void 0&&(this.sizeAttenuation=e.sizeAttenuation),e.map!==void 0&&(this.map=i[e.map]||null),e.matcap!==void 0&&(this.matcap=i[e.matcap]||null),e.alphaMap!==void 0&&(this.alphaMap=i[e.alphaMap]||null),e.bumpMap!==void 0&&(this.bumpMap=i[e.bumpMap]||null),e.bumpScale!==void 0&&(this.bumpScale=e.bumpScale),e.normalMap!==void 0&&(this.normalMap=i[e.normalMap]||null),e.normalMapType!==void 0&&(this.normalMapType=e.normalMapType),e.normalScale!==void 0){let n=e.normalScale;Array.isArray(n)===!1&&(n=[n,n]),this.normalScale=new oe().fromArray(n)}return e.displacementMap!==void 0&&(this.displacementMap=i[e.displacementMap]||null),e.displacementScale!==void 0&&(this.displacementScale=e.displacementScale),e.displacementBias!==void 0&&(this.displacementBias=e.displacementBias),e.roughnessMap!==void 0&&(this.roughnessMap=i[e.roughnessMap]||null),e.metalnessMap!==void 0&&(this.metalnessMap=i[e.metalnessMap]||null),e.emissiveMap!==void 0&&(this.emissiveMap=i[e.emissiveMap]||null),e.emissiveIntensity!==void 0&&(this.emissiveIntensity=e.emissiveIntensity),e.specularMap!==void 0&&(this.specularMap=i[e.specularMap]||null),e.specularIntensityMap!==void 0&&(this.specularIntensityMap=i[e.specularIntensityMap]||null),e.specularColorMap!==void 0&&(this.specularColorMap=i[e.specularColorMap]||null),e.envMap!==void 0&&(this.envMap=i[e.envMap]||null),e.envMapRotation!==void 0&&this.envMapRotation.fromArray(e.envMapRotation),e.envMapIntensity!==void 0&&(this.envMapIntensity=e.envMapIntensity),e.reflectivity!==void 0&&(this.reflectivity=e.reflectivity),e.refractionRatio!==void 0&&(this.refractionRatio=e.refractionRatio),e.lightMap!==void 0&&(this.lightMap=i[e.lightMap]||null),e.lightMapIntensity!==void 0&&(this.lightMapIntensity=e.lightMapIntensity),e.aoMap!==void 0&&(this.aoMap=i[e.aoMap]||null),e.aoMapIntensity!==void 0&&(this.aoMapIntensity=e.aoMapIntensity),e.gradientMap!==void 0&&(this.gradientMap=i[e.gradientMap]||null),e.clearcoatMap!==void 0&&(this.clearcoatMap=i[e.clearcoatMap]||null),e.clearcoatRoughnessMap!==void 0&&(this.clearcoatRoughnessMap=i[e.clearcoatRoughnessMap]||null),e.clearcoatNormalMap!==void 0&&(this.clearcoatNormalMap=i[e.clearcoatNormalMap]||null),e.clearcoatNormalScale!==void 0&&(this.clearcoatNormalScale=new oe().fromArray(e.clearcoatNormalScale)),e.diffuseRoughnessMap!==void 0&&(this.diffuseRoughnessMap=i[e.diffuseRoughnessMap]||null),e.iridescenceMap!==void 0&&(this.iridescenceMap=i[e.iridescenceMap]||null),e.iridescenceThicknessMap!==void 0&&(this.iridescenceThicknessMap=i[e.iridescenceThicknessMap]||null),e.transmissionMap!==void 0&&(this.transmissionMap=i[e.transmissionMap]||null),e.thicknessMap!==void 0&&(this.thicknessMap=i[e.thicknessMap]||null),e.anisotropyMap!==void 0&&(this.anisotropyMap=i[e.anisotropyMap]||null),e.sheenColorMap!==void 0&&(this.sheenColorMap=i[e.sheenColorMap]||null),e.sheenRoughnessMap!==void 0&&(this.sheenRoughnessMap=i[e.sheenRoughnessMap]||null),this}clone(){return new this.constructor().copy(this)}copy(e){this.name=e.name,this.blending=e.blending,this.side=e.side,this.vertexColors=e.vertexColors,this.opacity=e.opacity,this.transparent=e.transparent,this.blendSrc=e.blendSrc,this.blendDst=e.blendDst,this.blendEquation=e.blendEquation,this.blendSrcAlpha=e.blendSrcAlpha,this.blendDstAlpha=e.blendDstAlpha,this.blendEquationAlpha=e.blendEquationAlpha,this.blendColor.copy(e.blendColor),this.blendAlpha=e.blendAlpha,this.depthFunc=e.depthFunc,this.depthTest=e.depthTest,this.depthWrite=e.depthWrite,this.stencilWriteMask=e.stencilWriteMask,this.stencilFunc=e.stencilFunc,this.stencilRef=e.stencilRef,this.stencilFuncMask=e.stencilFuncMask,this.stencilFail=e.stencilFail,this.stencilZFail=e.stencilZFail,this.stencilZPass=e.stencilZPass,this.stencilWrite=e.stencilWrite;let i=e.clippingPlanes,n=null;if(i!==null){let s=i.length;n=new Array(s);for(let r=0;r!==s;++r)n[r]=i[r].clone()}return this.clippingPlanes=n,this.clipIntersection=e.clipIntersection,this.clipShadows=e.clipShadows,this.shadowSide=e.shadowSide,this.colorWrite=e.colorWrite,this.precision=e.precision,this.polygonOffset=e.polygonOffset,this.polygonOffsetFactor=e.polygonOffsetFactor,this.polygonOffsetUnits=e.polygonOffsetUnits,this.dithering=e.dithering,this.alphaTest=e.alphaTest,this.alphaHash=e.alphaHash,this.alphaToCoverage=e.alphaToCoverage,this.premultipliedAlpha=e.premultipliedAlpha,this.forceSinglePass=e.forceSinglePass,this.allowOverride=e.allowOverride,this.visible=e.visible,this.toneMapped=e.toneMapped,this.userData=JSON.parse(JSON.stringify(e.userData)),this}dispose(){this.dispatchEvent({type:"dispose"})}set needsUpdate(e){e===!0&&this.version++}};var mn=new P,dc=new P,Oo=new P,Bo=new P,Sn=class{constructor(e=new P,i=new P(0,0,-1)){this.origin=e,this.direction=i}set(e,i){return this.origin.copy(e),this.direction.copy(i),this}copy(e){return this.origin.copy(e.origin),this.direction.copy(e.direction),this}at(e,i){return i.copy(this.origin).addScaledVector(this.direction,e)}lookAt(e){return this.direction.copy(e).sub(this.origin).normalize(),this}recast(e){return this.origin.copy(this.at(e,mn)),this}closestPointToPoint(e,i){i.subVectors(e,this.origin);let n=i.dot(this.direction);return n<0?i.copy(this.origin):i.copy(this.origin).addScaledVector(this.direction,n)}distanceToPoint(e){return Math.sqrt(this.distanceSqToPoint(e))}distanceSqToPoint(e){let i=mn.subVectors(e,this.origin).dot(this.direction);return i<0?this.origin.distanceToSquared(e):(mn.copy(this.origin).addScaledVector(this.direction,i),mn.distanceToSquared(e))}distanceSqToSegment(e,i,n,s){dc.copy(e).add(i).multiplyScalar(.5),Oo.copy(i).sub(e).normalize(),Bo.copy(this.origin).sub(dc);let r=e.distanceTo(i)*.5,o=-this.direction.dot(Oo),a=Bo.dot(this.direction),l=-Bo.dot(Oo),c=Bo.lengthSq(),h=Math.abs(1-o*o),d,u,f,g;if(h>0)if(d=o*l-a,u=o*a-l,g=r*h,d>=0)if(u>=-g)if(u<=g){let y=1/h;d*=y,u*=y,f=d*(d+o*u+2*a)+u*(o*d+u+2*l)+c}else u=r,d=Math.max(0,-(o*u+a)),f=-d*d+u*(u+2*l)+c;else u=-r,d=Math.max(0,-(o*u+a)),f=-d*d+u*(u+2*l)+c;else u<=-g?(d=Math.max(0,-(-o*r+a)),u=d>0?-r:Math.min(Math.max(-r,-l),r),f=-d*d+u*(u+2*l)+c):u<=g?(d=0,u=Math.min(Math.max(-r,-l),r),f=u*(u+2*l)+c):(d=Math.max(0,-(o*r+a)),u=d>0?r:Math.min(Math.max(-r,-l),r),f=-d*d+u*(u+2*l)+c);else u=o>0?-r:r,d=Math.max(0,-(o*u+a)),f=-d*d+u*(u+2*l)+c;return n&&n.copy(this.origin).addScaledVector(this.direction,d),s&&s.copy(dc).addScaledVector(Oo,u),f}intersectSphere(e,i){if(e.radius<0)return null;mn.subVectors(e.center,this.origin);let n=mn.dot(this.direction),s=mn.dot(mn)-n*n,r=e.radius*e.radius;if(s>r)return null;let o=Math.sqrt(r-s),a=n-o,l=n+o;return l<0?null:a<0?this.at(l,i):this.at(a,i)}intersectsSphere(e){return e.radius<0?!1:this.distanceSqToPoint(e.center)<=e.radius*e.radius}distanceToPlane(e){let i=e.normal.dot(this.direction);if(i===0)return e.distanceToPoint(this.origin)===0?0:null;let n=-(this.origin.dot(e.normal)+e.constant)/i;return n>=0?n:null}intersectPlane(e,i){let n=this.distanceToPlane(e);return n===null?null:this.at(n,i)}intersectsPlane(e){let i=e.distanceToPoint(this.origin);return i===0||e.normal.dot(this.direction)*i<0}intersectBox(e,i){let n,s,r,o,a,l,c=1/this.direction.x,h=1/this.direction.y,d=1/this.direction.z,u=this.origin;return c>=0?(n=(e.min.x-u.x)*c,s=(e.max.x-u.x)*c):(n=(e.max.x-u.x)*c,s=(e.min.x-u.x)*c),h>=0?(r=(e.min.y-u.y)*h,o=(e.max.y-u.y)*h):(r=(e.max.y-u.y)*h,o=(e.min.y-u.y)*h),n>o||r>s||((r>n||isNaN(n))&&(n=r),(o<s||isNaN(s))&&(s=o),d>=0?(a=(e.min.z-u.z)*d,l=(e.max.z-u.z)*d):(a=(e.max.z-u.z)*d,l=(e.min.z-u.z)*d),n>l||a>s)||((a>n||n!==n)&&(n=a),(l<s||s!==s)&&(s=l),s<0)?null:this.at(n>=0?n:s,i)}intersectsBox(e){return this.intersectBox(e,mn)!==null}intersectTriangle(e,i,n,s,r){let o=this.origin,a=this.direction,l=a.x,c=a.y,h=a.z,d=e.x-o.x,u=e.y-o.y,f=e.z-o.z,g=i.x-o.x,y=i.y-o.y,m=i.z-o.z,p=n.x-o.x,x=n.y-o.y,E=n.z-o.z,_=Math.abs(l),T=Math.abs(c),w=Math.abs(h),v,S,I,C,U,k,O,R,F,X,H,te;if(_>=T&&_>=w?(I=l,k=d,F=g,te=p,l>=0?(v=c,S=h,C=u,U=f,O=y,R=m,X=x,H=E):(v=h,S=c,C=f,U=u,O=m,R=y,X=E,H=x)):T>=w?(I=c,k=u,F=y,te=x,c>=0?(v=h,S=l,C=f,U=d,O=m,R=g,X=E,H=p):(v=l,S=h,C=d,U=f,O=g,R=m,X=p,H=E)):(I=h,k=f,F=m,te=E,h>=0?(v=l,S=c,C=d,U=u,O=g,R=y,X=p,H=x):(v=c,S=l,C=u,U=d,O=y,R=g,X=x,H=p)),I===0)return null;let q=v/I,J=S/I,ie=1/I,Me=C-q*k,Pe=U-J*k,Z=O-q*F,ae=R-J*F,ye=X-q*te,xe=H-J*te,se=ye*ae-xe*Z,Te=Me*xe-Pe*ye,ze=Z*Pe-ae*Me;if(s){if(se<0||Te<0||ze<0)return null}else if((se<0||Te<0||ze<0)&&(se>0||Te>0||ze>0))return null;let Le=se+Te+ze;if(Le===0)return null;let nt=ie*(se*k+Te*F+ze*te);return(Le>0?nt<0:nt>0)?null:this.at(nt/Le,r)}applyMatrix4(e){return this.origin.applyMatrix4(e),this.direction.transformDirection(e),this}equals(e){return e.origin.equals(this.origin)&&e.direction.equals(this.direction)}clone(){return new this.constructor().copy(this)}},Wn=class extends bn{constructor(e){super(),this.isMeshBasicMaterial=!0,this.type="MeshBasicMaterial",this.color=new L(16777215),this.map=null,this.lightMap=null,this.lightMapIntensity=1,this.aoMap=null,this.aoMapIntensity=1,this.specularMap=null,this.alphaMap=null,this.envMap=null,this.envMapRotation=new Bn,this.combine=Dc,this.reflectivity=1,this.refractionRatio=.98,this.wireframe=!1,this.wireframeLinewidth=1,this.wireframeLinecap="round",this.wireframeLinejoin="round",this.fog=!0,this.setValues(e)}copy(e){return super.copy(e),this.color.copy(e.color),this.map=e.map,this.lightMap=e.lightMap,this.lightMapIntensity=e.lightMapIntensity,this.aoMap=e.aoMap,this.aoMapIntensity=e.aoMapIntensity,this.specularMap=e.specularMap,this.alphaMap=e.alphaMap,this.envMap=e.envMap,this.envMapRotation.copy(e.envMapRotation),this.combine=e.combine,this.reflectivity=e.reflectivity,this.refractionRatio=e.refractionRatio,this.wireframe=e.wireframe,this.wireframeLinewidth=e.wireframeLinewidth,this.wireframeLinecap=e.wireframeLinecap,this.wireframeLinejoin=e.wireframeLinejoin,this.fog=e.fog,this}},Bu=new at,ys=new Sn,Ho=new Gn,Hu=new P,Vo=new P,Go=new P,Wo=new P,fc=new P,Xo=new P,Vu=new P,qo=new P,qe=class extends Qt{constructor(e=new ft,i=new Wn){super(),this.isMesh=!0,this.type="Mesh",this.geometry=e,this.material=i,this.morphTargetDictionary=void 0,this.morphTargetInfluences=void 0,this.count=1,this.updateMorphTargets()}copy(e,i){return super.copy(e,i),e.morphTargetInfluences!==void 0?this.morphTargetInfluences=e.morphTargetInfluences.slice():this.morphTargetInfluences=void 0,e.morphTargetDictionary!==void 0?this.morphTargetDictionary=Object.assign({},e.morphTargetDictionary):this.morphTargetDictionary=void 0,this.material=Array.isArray(e.material)?e.material.slice():e.material,this.geometry=e.geometry,this}updateMorphTargets(){let i=this.geometry.morphAttributes,n=Object.keys(i);if(n.length>0){let s=i[n[0]];if(s!==void 0){this.morphTargetInfluences=[],this.morphTargetDictionary={};for(let r=0,o=s.length;r<o;r++){let a=s[r].name||String(r);this.morphTargetInfluences.push(0),this.morphTargetDictionary[a]=r}}}}getVertexPosition(e,i){let n=this.geometry,s=n.attributes.position,r=n.morphAttributes.position,o=n.morphTargetsRelative;i.fromBufferAttribute(s,e);let a=this.morphTargetInfluences;if(r&&a){Xo.set(0,0,0);for(let l=0,c=r.length;l<c;l++){let h=a[l],d=r[l];h!==0&&(fc.fromBufferAttribute(d,e),o?Xo.addScaledVector(fc,h):Xo.addScaledVector(fc.sub(i),h))}i.add(Xo)}return i}intersectsFrustum(e){return e.intersectsObject(this)}raycast(e,i){let n=this.geometry,s=this.material,r=this.matrixWorld;s!==void 0&&(n.boundingSphere===null&&n.computeBoundingSphere(),Ho.copy(n.boundingSphere),Ho.applyMatrix4(r),ys.copy(e.ray).recast(e.near),!(Ho.containsPoint(ys.origin)===!1&&(ys.intersectSphere(Ho,Hu)===null||ys.origin.distanceToSquared(Hu)>(e.far-e.near)**2))&&(Bu.copy(r).invert(),ys.copy(e.ray).applyMatrix4(Bu),!(n.boundingBox!==null&&ys.intersectsBox(n.boundingBox)===!1)&&this._computeIntersections(e,i,ys)))}_computeIntersections(e,i,n){let s,r=this.geometry,o=this.material,a=r.index,l=r.attributes.position,c=r.attributes.uv,h=r.attributes.uv1,d=r.attributes.normal,u=r.groups,f=r.drawRange;if(a!==null)if(Array.isArray(o))for(let g=0,y=u.length;g<y;g++){let m=u[g],p=o[m.materialIndex],x=Math.max(m.start,f.start),E=Math.min(a.count,Math.min(m.start+m.count,f.start+f.count));for(let _=x,T=E;_<T;_+=3){let w=a.getX(_),v=a.getX(_+1),S=a.getX(_+2);s=Yo(this,p,e,n,c,h,d,w,v,S),s&&(s.faceIndex=Math.floor(_/3),s.face.materialIndex=m.materialIndex,i.push(s))}}else{let g=Math.max(0,f.start),y=Math.min(a.count,f.start+f.count);for(let m=g,p=y;m<p;m+=3){let x=a.getX(m),E=a.getX(m+1),_=a.getX(m+2);s=Yo(this,o,e,n,c,h,d,x,E,_),s&&(s.faceIndex=Math.floor(m/3),i.push(s))}}else if(l!==void 0)if(Array.isArray(o))for(let g=0,y=u.length;g<y;g++){let m=u[g],p=o[m.materialIndex],x=Math.max(m.start,f.start),E=Math.min(l.count,Math.min(m.start+m.count,f.start+f.count));for(let _=x,T=E;_<T;_+=3){let w=_,v=_+1,S=_+2;s=Yo(this,p,e,n,c,h,d,w,v,S),s&&(s.faceIndex=Math.floor(_/3),s.face.materialIndex=m.materialIndex,i.push(s))}}else{let g=Math.max(0,f.start),y=Math.min(l.count,f.start+f.count);for(let m=g,p=y;m<p;m+=3){let x=m,E=m+1,_=m+2;s=Yo(this,o,e,n,c,h,d,x,E,_),s&&(s.faceIndex=Math.floor(m/3),i.push(s))}}}};function Z0(t,e,i,n,s,r,o,a){let l;if(e.side===ei?l=n.intersectTriangle(o,r,s,!0,a):l=n.intersectTriangle(s,r,o,e.side===sn,a),l===null)return null;qo.copy(a),qo.applyMatrix4(t.matrixWorld);let c=i.ray.origin.distanceTo(qo);return c<i.near||c>i.far?null:{distance:c,point:qo.clone(),object:t}}function Yo(t,e,i,n,s,r,o,a,l,c){t.getVertexPosition(a,Vo),t.getVertexPosition(l,Go),t.getVertexPosition(c,Wo);let h=Z0(t,e,i,n,Vo,Go,Wo,Vu);if(h){let d=new P;gn.getBarycoord(Vu,Vo,Go,Wo,d),s&&(h.uv=gn.getInterpolatedAttribute(s,a,l,c,d,new oe)),r&&(h.uv1=gn.getInterpolatedAttribute(r,a,l,c,d,new oe)),o&&(h.normal=gn.getInterpolatedAttribute(o,a,l,c,d,new P),h.normal.dot(n.direction)>0&&h.normal.multiplyScalar(-1));let u={a,b:l,c,normal:new P,materialIndex:0};gn.getNormal(Vo,Go,Wo,u.normal),h.face=u,h.barycoord=d}return h}var nr=class extends Zt{constructor(e=null,i=1,n=1,s,r,o,a,l,c=Nt,h=Nt,d,u){super(null,o,a,l,c,h,s,r,d,u),this.isDataTexture=!0,this.image={data:e,width:i,height:n},this.generateMipmaps=!1,this.flipY=!1,this.unpackAlignment=1}};var Xn=class extends Ve{constructor(e,i,n,s=1){super(e,i,n),this.isInstancedBufferAttribute=!0,this.meshPerAttribute=s}copy(e){return super.copy(e),this.meshPerAttribute=e.meshPerAttribute,this}toJSON(){let e=super.toJSON();return e.meshPerAttribute=this.meshPerAttribute,e.isInstancedBufferAttribute=!0,e}};var xs=new Gn,j0=new oe(.5,.5),Zo=new P,qn=class{constructor(e=new gi,i=new gi,n=new gi,s=new gi,r=new gi,o=new gi){this.planes=[e,i,n,s,r,o]}set(e,i,n,s,r,o){let a=this.planes;return a[0].copy(e),a[1].copy(i),a[2].copy(n),a[3].copy(s),a[4].copy(r),a[5].copy(o),this}copy(e){let i=this.planes;for(let n=0;n<6;n++)i[n].copy(e.planes[n]);return this}setFromProjectionMatrix(e,i=Vi,n=!1){let s=this.planes,r=e.elements,o=r[0],a=r[1],l=r[2],c=r[3],h=r[4],d=r[5],u=r[6],f=r[7],g=r[8],y=r[9],m=r[10],p=r[11],x=r[12],E=r[13],_=r[14],T=r[15];if(s[0].setComponents(c-o,f-h,p-g,T-x).normalize(),s[1].setComponents(c+o,f+h,p+g,T+x).normalize(),s[2].setComponents(c+a,f+d,p+y,T+E).normalize(),s[3].setComponents(c-a,f-d,p-y,T-E).normalize(),n)s[4].setComponents(l,u,m,_).normalize(),s[5].setComponents(c-l,f-u,p-m,T-_).normalize();else if(s[4].setComponents(c-l,f-u,p-m,T-_).normalize(),i===Vi)s[5].setComponents(c+l,f+u,p+m,T+_).normalize();else if(i===$s)s[5].setComponents(l,u,m,_).normalize();else throw new Error("THREE.Frustum.setFromProjectionMatrix(): Invalid coordinate system: "+i);return this}intersectsObject(e){if(e.boundingSphere!==void 0)e.boundingSphere===null&&e.computeBoundingSphere(),xs.copy(e.boundingSphere).applyMatrix4(e.matrixWorld);else{let i=e.geometry;i.boundingSphere===null&&i.computeBoundingSphere(),xs.copy(i.boundingSphere).applyMatrix4(e.matrixWorld)}return this.intersectsSphere(xs)}intersectsSprite(e){xs.center.set(0,0,0);let i=j0.distanceTo(e.center);return xs.radius=.7071067811865476+i,xs.applyMatrix4(e.matrixWorld),this.intersectsSphere(xs)}intersectsSphere(e){let i=this.planes,n=e.center,s=-e.radius;for(let r=0;r<6;r++)if(i[r].distanceToPoint(n)<s)return!1;return!0}intersectsBox(e){let i=this.planes;for(let n=0;n<6;n++){let s=i[n];if(Zo.x=s.normal.x>0?e.max.x:e.min.x,Zo.y=s.normal.y>0?e.max.y:e.min.y,Zo.z=s.normal.z>0?e.max.z:e.min.z,s.distanceToPoint(Zo)<0)return!1}return!0}containsPoint(e){let i=this.planes;for(let n=0;n<6;n++)if(i[n].distanceToPoint(e)<0)return!1;return!0}clone(){return new this.constructor().copy(this)}},Gu=new at,ma=class t{constructor(){this.coordinateSystem=Vi,this._frustums=[],this._count=0}setFromArrayCamera(e){let i=e.cameras,n=this._frustums;for(let s=0;s<i.length;s++){let r=i[s];Gu.multiplyMatrices(r.projectionMatrix,r.matrixWorldInverse),n[s]===void 0&&(n[s]=new qn),n[s].setFromProjectionMatrix(Gu,r.coordinateSystem,r.reversedDepth)}return this._count=i.length,this}getFrustum(e){return this._frustums[e]}intersectsObject(e){let i=this._frustums;for(let n=0;n<this._count;n++)if(i[n].intersectsObject(e))return!0;return!1}intersectsSprite(e){let i=this._frustums;for(let n=0;n<this._count;n++)if(i[n].intersectsSprite(e))return!0;return!1}intersectsSphere(e){let i=this._frustums;for(let n=0;n<this._count;n++)if(i[n].intersectsSphere(e))return!0;return!1}intersectsBox(e){let i=this._frustums;for(let n=0;n<this._count;n++)if(i[n].intersectsBox(e))return!0;return!1}containsPoint(e){let i=this._frustums;for(let n=0;n<this._count;n++)if(i[n].containsPoint(e))return!0;return!1}copy(e){this.coordinateSystem=e.coordinateSystem;let i=this._frustums,n=e._frustums;for(let s=0;s<e._count;s++)i[s]===void 0&&(i[s]=new qn),i[s].copy(n[s]);return this._count=e._count,this}clone(){return new t().copy(this)}};var ga=class extends bn{constructor(e){super(),this.isLineBasicMaterial=!0,this.type="LineBasicMaterial",this.color=new L(16777215),this.map=null,this.linewidth=1,this.linecap="round",this.linejoin="round",this.fog=!0,this.setValues(e)}copy(e){return super.copy(e),this.color.copy(e.color),this.map=e.map,this.linewidth=e.linewidth,this.linecap=e.linecap,this.linejoin=e.linejoin,this.fog=e.fog,this}},va=new P,ya=new P,Wu=new at,Dr=new Sn,jo=new Gn,pc=new P,Xu=new P,xa=class extends Qt{constructor(e=new ft,i=new ga){super(),this.isLine=!0,this.type="Line",this.geometry=e,this.material=i,this.morphTargetDictionary=void 0,this.morphTargetInfluences=void 0,this.updateMorphTargets()}copy(e,i){return super.copy(e,i),e.morphTargetInfluences!==void 0?this.morphTargetInfluences=e.morphTargetInfluences.slice():this.morphTargetInfluences=void 0,e.morphTargetDictionary!==void 0?this.morphTargetDictionary=Object.assign({},e.morphTargetDictionary):this.morphTargetDictionary=void 0,this.material=Array.isArray(e.material)?e.material.slice():e.material,this.geometry=e.geometry,this}computeLineDistances(){let e=this.geometry;if(e.index===null){let i=e.attributes.position,n=[0];for(let s=1,r=i.count;s<r;s++)va.fromBufferAttribute(i,s-1),ya.fromBufferAttribute(i,s),n[s]=n[s-1],n[s]+=va.distanceTo(ya);e.setAttribute("lineDistance",new Ke(n,1))}else Ne("Line.computeLineDistances(): Computation only possible with non-indexed BufferGeometry.");return this}intersectsFrustum(e){return e.intersectsObject(this)}raycast(e,i){let n=this.geometry,s=this.matrixWorld,r=e.params.Line.threshold,o=n.drawRange;if(n.boundingSphere===null&&n.computeBoundingSphere(),jo.copy(n.boundingSphere),jo.applyMatrix4(s),jo.radius+=r,e.ray.intersectsSphere(jo)===!1)return;Wu.copy(s).invert(),Dr.copy(e.ray).applyMatrix4(Wu);let a=r/((this.scale.x+this.scale.y+this.scale.z)/3),l=a*a,c=this.isLineSegments?2:1,h=n.index,u=n.attributes.position;if(h!==null){let f=Math.max(0,o.start),g=Math.min(h.count,o.start+o.count);for(let y=f,m=g-1;y<m;y+=c){let p=h.getX(y),x=h.getX(y+1),E=Ko(this,e,Dr,l,p,x,y);E&&i.push(E)}if(this.isLineLoop){let y=h.getX(g-1),m=h.getX(f),p=Ko(this,e,Dr,l,y,m,g-1);p&&i.push(p)}}else{let f=Math.max(0,o.start),g=Math.min(u.count,o.start+o.count);for(let y=f,m=g-1;y<m;y+=c){let p=Ko(this,e,Dr,l,y,y+1,y);p&&i.push(p)}if(this.isLineLoop){let y=Ko(this,e,Dr,l,g-1,f,g-1);y&&i.push(y)}}}updateMorphTargets(){let i=this.geometry.morphAttributes,n=Object.keys(i);if(n.length>0){let s=i[n[0]];if(s!==void 0){this.morphTargetInfluences=[],this.morphTargetDictionary={};for(let r=0,o=s.length;r<o;r++){let a=s[r].name||String(r);this.morphTargetInfluences.push(0),this.morphTargetDictionary[a]=r}}}}};function Ko(t,e,i,n,s,r,o){let a=t.geometry.attributes.position;if(va.fromBufferAttribute(a,s),ya.fromBufferAttribute(a,r),i.distanceSqToSegment(va,ya,pc,Xu)>n)return;pc.applyMatrix4(t.matrixWorld);let c=e.ray.origin.distanceTo(pc);if(!(c<e.near||c>e.far))return{distance:c,point:Xu.clone().applyMatrix4(t.matrixWorld),index:o,face:null,faceIndex:null,barycoord:null,object:t}}var qu=new P,Yu=new P,Hr=class extends xa{constructor(e,i){super(e,i),this.isLineSegments=!0,this.type="LineSegments"}computeLineDistances(){let e=this.geometry;if(e.index===null){let i=e.attributes.position,n=[];for(let s=0,r=i.count;s<r;s+=2)qu.fromBufferAttribute(i,s),Yu.fromBufferAttribute(i,s+1),n[s]=s===0?0:n[s-1],n[s+1]=n[s]+qu.distanceTo(Yu);e.setAttribute("lineDistance",new Ke(n,1))}else Ne("LineSegments.computeLineDistances(): Computation only possible with non-indexed BufferGeometry.");return this}};var _a=class extends bn{constructor(e){super(),this.isPointsMaterial=!0,this.type="PointsMaterial",this.color=new L(16777215),this.map=null,this.alphaMap=null,this.size=1,this.sizeAttenuation=!0,this.fog=!0,this.setValues(e)}copy(e){return super.copy(e),this.color.copy(e.color),this.map=e.map,this.alphaMap=e.alphaMap,this.size=e.size,this.sizeAttenuation=e.sizeAttenuation,this.fog=e.fog,this}},Zu=new at,bc=new Sn,$o=new Gn,Jo=new P,Ei=class extends Qt{constructor(e=new ft,i=new _a){super(),this.isPoints=!0,this.type="Points",this.geometry=e,this.material=i,this.morphTargetDictionary=void 0,this.morphTargetInfluences=void 0,this.updateMorphTargets()}copy(e,i){return super.copy(e,i),e.morphTargetInfluences!==void 0?this.morphTargetInfluences=e.morphTargetInfluences.slice():this.morphTargetInfluences=void 0,e.morphTargetDictionary!==void 0?this.morphTargetDictionary=Object.assign({},e.morphTargetDictionary):this.morphTargetDictionary=void 0,this.material=Array.isArray(e.material)?e.material.slice():e.material,this.geometry=e.geometry,this}intersectsFrustum(e){return e.intersectsObject(this)}raycast(e,i){let n=this.geometry,s=this.matrixWorld,r=e.params.Points.threshold,o=n.drawRange;if(n.boundingSphere===null&&n.computeBoundingSphere(),$o.copy(n.boundingSphere),$o.applyMatrix4(s),$o.radius+=r,e.ray.intersectsSphere($o)===!1)return;Zu.copy(s).invert(),bc.copy(e.ray).applyMatrix4(Zu);let a=r/((this.scale.x+this.scale.y+this.scale.z)/3),l=a*a,c=n.index,d=n.attributes.position;if(c!==null){let u=Math.max(0,o.start),f=Math.min(c.count,o.start+o.count);for(let g=u,y=f;g<y;g++){let m=c.getX(g);Jo.fromBufferAttribute(d,m),ju(Jo,m,l,s,e,i,this)}}else{let u=Math.max(0,o.start),f=Math.min(d.count,o.start+o.count);for(let g=u,y=f;g<y;g++)Jo.fromBufferAttribute(d,g),ju(Jo,g,l,s,e,i,this)}}updateMorphTargets(){let i=this.geometry.morphAttributes,n=Object.keys(i);if(n.length>0){let s=i[n[0]];if(s!==void 0){this.morphTargetInfluences=[],this.morphTargetDictionary={};for(let r=0,o=s.length;r<o;r++){let a=s[r].name||String(r);this.morphTargetInfluences.push(0),this.morphTargetDictionary[a]=r}}}}};function ju(t,e,i,n,s,r,o){let a=bc.distanceSqToPoint(t);if(a<i){let l=new P;bc.closestPointToPoint(t,l),l.applyMatrix4(n);let c=s.ray.origin.distanceTo(l);if(c<s.near||c>s.far)return;r.push({distance:c,distanceToRay:Math.sqrt(a),point:l,index:e,face:null,faceIndex:null,barycoord:null,object:o})}}var Yn=class extends Zt{constructor(e=[],i,n,s,r,o,a,l,c,h,d,u){super(null,o,a,l,c,h,s,r,d,u),this.isCompressedTexture=!0,this.image={width:i,height:n},this.mipmaps=e,this.flipY=!1,this.generateMipmaps=!1}};var Vr=class extends Zt{constructor(e=[],i=Ts,n,s,r,o,a,l,c,h){super(e,i,n,s,r,o,a,l,c,h),this.isCubeTexture=!0,this.flipY=!1}get images(){return this.image}set images(e){this.image=e}},Mn=class extends Zt{constructor(e,i,n,s,r,o,a,l,c){super(e,i,n,s,r,o,a,l,c),this.isCanvasTexture=!0,this.needsUpdate=!0}};var wn=class extends Zt{constructor(e,i,n=Ki,s,r,o,a=Nt,l=Nt,c,h=xn,d=1){if(h!==xn&&h!==An)throw new Error("THREE.DepthTexture: format must be either THREE.DepthFormat or THREE.DepthStencilFormat");let u={width:e,height:i,depth:d};super(u,s,r,o,a,l,h,n,c),this.isDepthTexture=!0,this.flipY=!1,this.generateMipmaps=!1,this.compareFunction=null}copy(e){return super.copy(e),this.source=new _n(Object.assign({},e.image)),this.compareFunction=e.compareFunction,this}toJSON(e){let i=super.toJSON(e);return i.compareFunction=this.compareFunction,i}},Gr=class extends wn{constructor(e,i=Ki,n=Ts,s,r,o=Nt,a=Nt,l,c=xn){let h={width:e,height:e,depth:1},d=[h,h,h,h,h,h];super(e,e,i,n,s,r,o,a,l,c),this.image=d,this.isCubeDepthTexture=!0,this.isCubeTexture=!0}get images(){return this.image}set images(e){this.image=e}},Wr=class extends Zt{constructor(e=null){super(),this.sourceTexture=e,this.isExternalTexture=!0}copy(e){return super.copy(e),this.sourceTexture=e.sourceTexture,this}},Zn=class t extends ft{constructor(e=1,i=1,n=1,s=1,r=1,o=1){super(),this.type="BoxGeometry",this.parameters={width:e,height:i,depth:n,widthSegments:s,heightSegments:r,depthSegments:o};let a=this;s=Math.floor(s),r=Math.floor(r),o=Math.floor(o);let l=[],c=[],h=[],d=[],u=0,f=0;g("z","y","x",-1,-1,n,i,e,o,r,0),g("z","y","x",1,-1,n,i,-e,o,r,1),g("x","z","y",1,1,e,n,i,s,o,2),g("x","z","y",1,-1,e,n,-i,s,o,3),g("x","y","z",1,-1,e,i,n,s,r,4),g("x","y","z",-1,-1,e,i,-n,s,r,5),this.setIndex(l),this.setAttribute("position",new Ke(c,3)),this.setAttribute("normal",new Ke(h,3)),this.setAttribute("uv",new Ke(d,2));function g(y,m,p,x,E,_,T,w,v,S,I){let C=_/v,U=T/S,k=_/2,O=T/2,R=w/2,F=v+1,X=S+1,H=0,te=0,q=new P;for(let J=0;J<X;J++){let ie=J*U-O;for(let Me=0;Me<F;Me++){let Pe=Me*C-k;q[y]=Pe*x,q[m]=ie*E,q[p]=R,c.push(q.x,q.y,q.z),q[y]=0,q[m]=0,q[p]=w>0?1:-1,h.push(q.x,q.y,q.z),d.push(Me/v),d.push(1-J/S),H+=1}}for(let J=0;J<S;J++)for(let ie=0;ie<v;ie++){let Me=u+ie+F*J,Pe=u+ie+F*(J+1),Z=u+(ie+1)+F*(J+1),ae=u+(ie+1)+F*J;l.push(Me,Pe,ae),l.push(Pe,Z,ae),te+=6}a.addGroup(f,te,I),f+=te,u+=H}}copy(e){return super.copy(e),this.parameters=Object.assign({},e.parameters),this}static fromJSON(e){return new t(e.width,e.height,e.depth,e.widthSegments,e.heightSegments,e.depthSegments)}};var Xr=class t extends ft{constructor(e=1,i=1,n=1,s=32,r=1,o=!1,a=0,l=Math.PI*2){super(),this.type="CylinderGeometry",this.parameters={radiusTop:e,radiusBottom:i,height:n,radialSegments:s,heightSegments:r,openEnded:o,thetaStart:a,thetaLength:l};let c=this;s=Math.floor(s),r=Math.floor(r);let h=[],d=[],u=[],f=[],g=0,y=[],m=n/2,p=0;x(),o===!1&&(e>0&&E(!0),i>0&&E(!1)),this.setIndex(h),this.setAttribute("position",new Ke(d,3)),this.setAttribute("normal",new Ke(u,3)),this.setAttribute("uv",new Ke(f,2));function x(){let _=new P,T=new P,w=0,v=(i-e)/n;for(let S=0;S<=r;S++){let I=[],C=S/r,U=C*(i-e)+e;for(let k=0;k<=s;k++){let O=k/s,R=O*l+a,F=Math.sin(R),X=Math.cos(R);T.x=U*F,T.y=-C*n+m,T.z=U*X,d.push(T.x,T.y,T.z),_.set(F,v,X).normalize(),u.push(_.x,_.y,_.z),f.push(O,1-C),I.push(g++)}y.push(I)}for(let S=0;S<s;S++)for(let I=0;I<r;I++){let C=y[I][S],U=y[I+1][S],k=y[I+1][S+1],O=y[I][S+1];(e>0||I!==0)&&(h.push(C,U,O),w+=3),(i>0||I!==r-1)&&(h.push(U,k,O),w+=3)}c.addGroup(p,w,0),p+=w}function E(_){let T=g,w=new oe,v=new P,S=0,I=_===!0?e:i,C=_===!0?1:-1;for(let k=1;k<=s;k++)d.push(0,m*C,0),u.push(0,C,0),f.push(.5,.5),g++;let U=g;for(let k=0;k<=s;k++){let R=k/s*l+a,F=Math.cos(R),X=Math.sin(R);v.x=I*X,v.y=m*C,v.z=I*F,d.push(v.x,v.y,v.z),u.push(0,C,0),w.x=F*.5+.5,w.y=X*.5*C+.5,f.push(w.x,w.y),g++}for(let k=0;k<s;k++){let O=T+k,R=U+k;_===!0?h.push(R,R+1,O):h.push(R+1,R,O),S+=3}c.addGroup(p,S,_===!0?1:2),p+=S}}copy(e){return super.copy(e),this.parameters=Object.assign({},e.parameters),this}static fromJSON(e){return new t(e.radiusTop,e.radiusBottom,e.height,e.radialSegments,e.heightSegments,e.openEnded,e.thetaStart,e.thetaLength)}};var qr=class t extends ft{constructor(e=[],i=[],n=1,s=0){super(),this.type="PolyhedronGeometry",this.parameters={vertices:e,indices:i,radius:n,detail:s};let r=[],o=[];a(s),c(n),h(),this.setAttribute("position",new Ke(r,3)),this.setAttribute("normal",new Ke(r.slice(),3)),this.setAttribute("uv",new Ke(o,2)),s===0?this.computeVertexNormals():this.normalizeNormals();function a(x){let E=new P,_=new P,T=new P;for(let w=0;w<i.length;w+=3)f(i[w+0],E),f(i[w+1],_),f(i[w+2],T),l(E,_,T,x)}function l(x,E,_,T){let w=T+1,v=[];for(let S=0;S<=w;S++){v[S]=[];let I=x.clone().lerp(_,S/w),C=E.clone().lerp(_,S/w),U=w-S;for(let k=0;k<=U;k++)k===0&&S===w?v[S][k]=I:v[S][k]=I.clone().lerp(C,k/U)}for(let S=0;S<w;S++)for(let I=0;I<2*(w-S)-1;I++){let C=Math.floor(I/2);I%2===0?(u(v[S][C+1]),u(v[S+1][C]),u(v[S][C])):(u(v[S][C+1]),u(v[S+1][C+1]),u(v[S+1][C]))}}function c(x){let E=new P;for(let _=0;_<r.length;_+=3)E.x=r[_+0],E.y=r[_+1],E.z=r[_+2],E.normalize().multiplyScalar(x),r[_+0]=E.x,r[_+1]=E.y,r[_+2]=E.z}function h(){let x=new P;for(let E=0;E<r.length;E+=3){x.x=r[E+0],x.y=r[E+1],x.z=r[E+2];let _=m(x)/2/Math.PI+.5,T=p(x)/Math.PI+.5;o.push(_,1-T)}g(),d()}function d(){for(let x=0;x<o.length;x+=6){let E=o[x+0],_=o[x+2],T=o[x+4],w=Math.max(E,_,T),v=Math.min(E,_,T);w>.9&&v<.1&&(E<.2&&(o[x+0]+=1),_<.2&&(o[x+2]+=1),T<.2&&(o[x+4]+=1))}}function u(x){r.push(x.x,x.y,x.z)}function f(x,E){let _=x*3;E.x=e[_+0],E.y=e[_+1],E.z=e[_+2]}function g(){let x=new P,E=new P,_=new P,T=new P,w=new oe,v=new oe,S=new oe;for(let I=0,C=0;I<r.length;I+=9,C+=6){x.set(r[I+0],r[I+1],r[I+2]),E.set(r[I+3],r[I+4],r[I+5]),_.set(r[I+6],r[I+7],r[I+8]),w.set(o[C+0],o[C+1]),v.set(o[C+2],o[C+3]),S.set(o[C+4],o[C+5]),T.copy(x).add(E).add(_).divideScalar(3);let U=m(T);y(w,C+0,x,U),y(v,C+2,E,U),y(S,C+4,_,U)}}function y(x,E,_,T){T<0&&x.x===1&&(o[E]=x.x-1),_.x===0&&_.z===0&&(o[E]=T/2/Math.PI+.5)}function m(x){return Math.atan2(x.z,-x.x)}function p(x){return Math.atan2(-x.y,Math.sqrt(x.x*x.x+x.z*x.z))}}copy(e){return super.copy(e),this.parameters=Object.assign({},e.parameters),this}static fromJSON(e){return new t(e.vertices,e.indices,e.radius,e.detail)}};var Qo=new P,ea=new P,mc=new P,ta=new gn,Yr=class extends ft{constructor(e=null,i=1){if(super(),this.type="EdgesGeometry",this.parameters={geometry:e,thresholdAngle:i},e!==null){let s=Math.pow(10,4),r=Math.cos(Xs*i),o=e.getIndex(),a=e.getAttribute("position"),l=o?o.count:a.count,c=[0,0,0],h=["a","b","c"],d=new Array(3),u=new Map,f=[];for(let g=0;g<l;g+=3){o?(c[0]=o.getX(g),c[1]=o.getX(g+1),c[2]=o.getX(g+2)):(c[0]=g,c[1]=g+1,c[2]=g+2);let{a:y,b:m,c:p}=ta;if(y.fromBufferAttribute(a,c[0]),m.fromBufferAttribute(a,c[1]),p.fromBufferAttribute(a,c[2]),ta.getNormal(mc),d[0]=`${Math.round(y.x*s)},${Math.round(y.y*s)},${Math.round(y.z*s)}`,d[1]=`${Math.round(m.x*s)},${Math.round(m.y*s)},${Math.round(m.z*s)}`,d[2]=`${Math.round(p.x*s)},${Math.round(p.y*s)},${Math.round(p.z*s)}`,!(d[0]===d[1]||d[1]===d[2]||d[2]===d[0]))for(let x=0;x<3;x++){let E=(x+1)%3,_=d[x],T=d[E],w=ta[h[x]],v=ta[h[E]],S=`${_}_${T}`,I=`${T}_${_}`,C=u.get(I);C?(mc.dot(C.normal)<=r&&(f.push(w.x,w.y,w.z),f.push(v.x,v.y,v.z)),u.set(I,null)):u.has(S)||u.set(S,{index0:c[x],index1:c[E],normal:mc.clone()})}}for(let g of u.values())if(g){let{index0:y,index1:m}=g;Qo.fromBufferAttribute(a,y),ea.fromBufferAttribute(a,m),f.push(Qo.x,Qo.y,Qo.z),f.push(ea.x,ea.y,ea.z)}this.setAttribute("position",new Ke(f,3))}}copy(e){return super.copy(e),this.parameters=Object.assign({},e.parameters),this}};var Zr=class t extends qr{constructor(e=1,i=0){let n=(1+Math.sqrt(5))/2,s=[-1,n,0,1,n,0,-1,-n,0,1,-n,0,0,-1,n,0,1,n,0,-1,-n,0,1,-n,n,0,-1,n,0,1,-n,0,-1,-n,0,1],r=[0,11,5,0,5,1,0,1,7,0,7,10,0,10,11,1,5,9,5,11,4,11,10,2,10,7,6,7,1,8,3,9,4,3,4,2,3,2,6,3,6,8,3,8,9,4,9,5,2,4,11,6,2,10,8,6,7,9,8,1];super(s,r,e,i),this.type="IcosahedronGeometry",this.parameters={radius:e,detail:i}}static fromJSON(e){return new t(e.radius,e.detail)}};var jr=class t extends qr{constructor(e=1,i=0){let n=[1,0,0,-1,0,0,0,1,0,0,-1,0,0,0,1,0,0,-1],s=[0,2,4,0,4,3,0,3,5,0,5,2,1,2,5,1,5,3,1,3,4,1,4,2];super(n,s,e,i),this.type="OctahedronGeometry",this.parameters={radius:e,detail:i}}static fromJSON(e){return new t(e.radius,e.detail)}},Ct=class t extends ft{constructor(e=1,i=1,n=1,s=1){super(),this.type="PlaneGeometry",this.parameters={width:e,height:i,widthSegments:n,heightSegments:s};let r=e/2,o=i/2,a=Math.floor(n),l=Math.floor(s),c=a+1,h=l+1,d=e/a,u=i/l,f=[],g=[],y=[],m=[];for(let p=0;p<h;p++){let x=p*u-o;for(let E=0;E<c;E++){let _=E*d-r;g.push(_,-x,0),y.push(0,0,1),m.push(E/a),m.push(1-p/l)}}for(let p=0;p<l;p++)for(let x=0;x<a;x++){let E=x+c*p,_=x+c*(p+1),T=x+1+c*(p+1),w=x+1+c*p;f.push(E,_,w),f.push(_,T,w)}this.setIndex(f),this.setAttribute("position",new Ke(g,3)),this.setAttribute("normal",new Ke(y,3)),this.setAttribute("uv",new Ke(m,2))}copy(e){return super.copy(e),this.parameters=Object.assign({},e.parameters),this}static fromJSON(e){return new t(e.width,e.height,e.widthSegments,e.heightSegments)}},nn=class t extends ft{constructor(e=.5,i=1,n=32,s=1,r=0,o=Math.PI*2){super(),this.type="RingGeometry",this.parameters={innerRadius:e,outerRadius:i,thetaSegments:n,phiSegments:s,thetaStart:r,thetaLength:o},n=Math.max(3,n),s=Math.max(1,s);let a=[],l=[],c=[],h=[],d=e,u=(i-e)/s,f=new P,g=new oe;for(let y=0;y<=s;y++){for(let m=0;m<=n;m++){let p=r+m/n*o;f.x=d*Math.cos(p),f.y=d*Math.sin(p),l.push(f.x,f.y,f.z),c.push(0,0,1),g.x=(f.x/i+1)/2,g.y=(f.y/i+1)/2,h.push(g.x,g.y)}d+=u}for(let y=0;y<s;y++){let m=y*(n+1);for(let p=0;p<n;p++){let x=p+m,E=x,_=x+n+1,T=x+n+2,w=x+1;a.push(E,_,w),a.push(_,T,w)}}this.setIndex(a),this.setAttribute("position",new Ke(l,3)),this.setAttribute("normal",new Ke(c,3)),this.setAttribute("uv",new Ke(h,2))}copy(e){return super.copy(e),this.parameters=Object.assign({},e.parameters),this}static fromJSON(e){return new t(e.innerRadius,e.outerRadius,e.thetaSegments,e.phiSegments,e.thetaStart,e.thetaLength)}};var Ui=class t extends ft{constructor(e=1,i=32,n=16,s=0,r=Math.PI*2,o=0,a=Math.PI){super(),this.type="SphereGeometry",this.parameters={radius:e,widthSegments:i,heightSegments:n,phiStart:s,phiLength:r,thetaStart:o,thetaLength:a},i=Math.max(3,Math.floor(i)),n=Math.max(2,Math.floor(n));let l=Math.min(o+a,Math.PI),c=0,h=[],d=new P,u=new P,f=[],g=[],y=[],m=[];for(let p=0;p<=n;p++){let x=[],E=p/n,_=o+E*a,T=e*Math.cos(_),w=Math.sqrt(e*e-T*T),v=0;p===0&&o===0?v=.5/i:p===n&&l===Math.PI&&(v=-.5/i);for(let S=0;S<=i;S++){let I=S/i,C=s+I*r;d.x=-w*Math.cos(C),d.y=T,d.z=w*Math.sin(C),g.push(d.x,d.y,d.z),u.copy(d).normalize(),y.push(u.x,u.y,u.z),m.push(I+v,1-E),x.push(c++)}h.push(x)}for(let p=0;p<n;p++)for(let x=0;x<i;x++){let E=h[p][x+1],_=h[p][x],T=h[p+1][x],w=h[p+1][x+1];(p!==0||o>0)&&f.push(E,_,w),(p!==n-1||l<Math.PI)&&f.push(_,T,w)}this.setIndex(f),this.setAttribute("position",new Ke(g,3)),this.setAttribute("normal",new Ke(y,3)),this.setAttribute("uv",new Ke(m,2))}copy(e){return super.copy(e),this.parameters=Object.assign({},e.parameters),this}static fromJSON(e){return new t(e.radius,e.widthSegments,e.heightSegments,e.phiStart,e.phiLength,e.thetaStart,e.thetaLength)}};function Rs(t){let e={};for(let i in t){e[i]={};for(let n in t[i]){let s=t[i][n];if(Ku(s))s.isRenderTargetTexture?(Ne("UniformsUtils: Textures of render targets cannot be cloned via cloneUniforms() or mergeUniforms()."),e[i][n]=null):e[i][n]=s.clone();else if(Array.isArray(s))if(Ku(s[0])){let r=[];for(let o=0,a=s.length;o<a;o++)r[o]=s[o].clone();e[i][n]=r}else e[i][n]=s.slice();else e[i][n]=s}}return e}function ci(t){let e={};for(let i=0;i<t.length;i++){let n=Rs(t[i]);for(let s in n)e[s]=n[s]}return e}function Ku(t){return t&&(t.isColor||t.isMatrix3||t.isMatrix4||t.isVector2||t.isVector3||t.isVector4||t.isTexture||t.isQuaternion)}function K0(t){let e=[];for(let i=0;i<t.length;i++)e.push(t[i].clone());return e}function jc(t){let e=t.getRenderTarget();return e===null?t.outputColorSpace:e.isXRRenderTarget===!0?e.texture.colorSpace:Ze.workingColorSpace}var Rn={clone:Rs,merge:ci},$0=`void main() {
	gl_Position = projectionMatrix * modelViewMatrix * vec4( position, 1.0 );
}`,J0=`void main() {
	gl_FragColor = vec4( 1.0, 0.0, 0.0, 1.0 );
}`,ve=class extends bn{constructor(e){super(),this.isShaderMaterial=!0,this.type="ShaderMaterial",this.defines={},this.uniforms={},this.uniformsGroups=[],this.vertexShader=$0,this.fragmentShader=J0,this.linewidth=1,this.wireframe=!1,this.wireframeLinewidth=1,this.fog=!1,this.lights=!1,this.clipping=!1,this.forceSinglePass=!0,this.extensions={clipCullDistance:!1,multiDraw:!1},this.defaultAttributeValues={color:[1,1,1],uv:[0,0],uv1:[0,0]},this.index0AttributeName=void 0,this.uniformsNeedUpdate=!1,this.glslVersion=null,e!==void 0&&this.setValues(e)}copy(e){return super.copy(e),this.fragmentShader=e.fragmentShader,this.vertexShader=e.vertexShader,this.uniforms=Rs(e.uniforms),this.uniformsGroups=K0(e.uniformsGroups),this.defines=Object.assign({},e.defines),this.wireframe=e.wireframe,this.wireframeLinewidth=e.wireframeLinewidth,this.fog=e.fog,this.lights=e.lights,this.clipping=e.clipping,this.extensions=Object.assign({},e.extensions),this.glslVersion=e.glslVersion,this.defaultAttributeValues=Object.assign({},e.defaultAttributeValues),this.index0AttributeName=e.index0AttributeName,this.uniformsNeedUpdate=e.uniformsNeedUpdate,this}toJSON(e){let i=super.toJSON(e);i.glslVersion=this.glslVersion,i.uniforms={};for(let s in this.uniforms){let o=this.uniforms[s].value;o&&o.isTexture?i.uniforms[s]={type:"t",value:o.toJSON(e).uuid}:o&&o.isColor?i.uniforms[s]={type:"c",value:o.getHex()}:o&&o.isVector2?i.uniforms[s]={type:"v2",value:o.toArray()}:o&&o.isVector3?i.uniforms[s]={type:"v3",value:o.toArray()}:o&&o.isVector4?i.uniforms[s]={type:"v4",value:o.toArray()}:o&&o.isMatrix3?i.uniforms[s]={type:"m3",value:o.toArray()}:o&&o.isMatrix4?i.uniforms[s]={type:"m4",value:o.toArray()}:i.uniforms[s]={value:o}}Object.keys(this.defines).length>0&&(i.defines=this.defines),i.vertexShader=this.vertexShader,i.fragmentShader=this.fragmentShader,i.lights=this.lights,i.clipping=this.clipping;let n={};for(let s in this.extensions)this.extensions[s]===!0&&(n[s]=!0);return Object.keys(n).length>0&&(i.extensions=n),i}fromJSON(e,i){if(super.fromJSON(e,i),e.uniforms!==void 0)for(let n in e.uniforms){let s=e.uniforms[n];switch(this.uniforms[n]={},s.type){case"t":this.uniforms[n].value=i[s.value]||null;break;case"c":this.uniforms[n].value=new L().setHex(s.value);break;case"v2":this.uniforms[n].value=new oe().fromArray(s.value);break;case"v3":this.uniforms[n].value=new P().fromArray(s.value);break;case"v4":this.uniforms[n].value=new yt().fromArray(s.value);break;case"m3":this.uniforms[n].value=new Oe().fromArray(s.value);break;case"m4":this.uniforms[n].value=new at().fromArray(s.value);break;default:this.uniforms[n].value=s.value}}if(e.defines!==void 0&&(this.defines=e.defines),e.vertexShader!==void 0&&(this.vertexShader=e.vertexShader),e.fragmentShader!==void 0&&(this.fragmentShader=e.fragmentShader),e.glslVersion!==void 0&&(this.glslVersion=e.glslVersion),e.extensions!==void 0)for(let n in e.extensions)this.extensions[n]=e.extensions[n];return e.lights!==void 0&&(this.lights=e.lights),e.clipping!==void 0&&(this.clipping=e.clipping),this}},sr=class extends ve{constructor(e){super(e),this.isRawShaderMaterial=!0,this.type="RawShaderMaterial"}};var ba=class extends bn{constructor(e){super(),this.isMeshDepthMaterial=!0,this.type="MeshDepthMaterial",this.depthPacking=Ad,this.map=null,this.alphaMap=null,this.displacementMap=null,this.displacementScale=1,this.displacementBias=0,this.wireframe=!1,this.wireframeLinewidth=1,this.setValues(e)}copy(e){return super.copy(e),this.depthPacking=e.depthPacking,this.map=e.map,this.alphaMap=e.alphaMap,this.displacementMap=e.displacementMap,this.displacementScale=e.displacementScale,this.displacementBias=e.displacementBias,this.wireframe=e.wireframe,this.wireframeLinewidth=e.wireframeLinewidth,this}},Sa=class extends bn{constructor(e){super(),this.isMeshDistanceMaterial=!0,this.type="MeshDistanceMaterial",this.map=null,this.alphaMap=null,this.displacementMap=null,this.displacementScale=1,this.displacementBias=0,this.setValues(e)}copy(e){return super.copy(e),this.map=e.map,this.alphaMap=e.alphaMap,this.displacementMap=e.displacementMap,this.displacementScale=e.displacementScale,this.displacementBias=e.displacementBias,this}};function Vs(t,e){return!t||t.constructor===e?t:typeof e.BYTES_PER_ELEMENT=="number"?new e(t):Array.prototype.slice.call(t)}function ia(t){return t!==void 0&&t.inTangents!==void 0&&t.outTangents!==void 0}var jn=class{constructor(e,i,n,s){this.parameterPositions=e,this._cachedIndex=0,this.resultBuffer=s!==void 0?s:new i.constructor(n),this.sampleValues=i,this.valueSize=n,this.settings=null,this.DefaultSettings_={}}evaluate(e){let i=this.parameterPositions,n=this._cachedIndex,s=i[n],r=i[n-1];i:{e:{let o;t:{n:if(!(e<s)){for(let a=n+2;;){if(s===void 0){if(e<r)break n;return n=i.length,this._cachedIndex=n,this.copySampleValue_(n-1)}if(n===a)break;if(r=s,s=i[++n],e<s)break e}o=i.length;break t}if(!(e>=r)){let a=i[1];e<a&&(n=2,r=a);for(let l=n-2;;){if(r===void 0)return this._cachedIndex=0,this.copySampleValue_(0);if(n===l)break;if(s=r,r=i[--n-1],e>=r)break e}o=n,n=0;break t}break i}for(;n<o;){let a=n+o>>>1;e<i[a]?o=a:n=a+1}if(s=i[n],r=i[n-1],r===void 0)return this._cachedIndex=0,this.copySampleValue_(0);if(s===void 0)return n=i.length,this._cachedIndex=n,this.copySampleValue_(n-1)}this._cachedIndex=n,this.intervalChanged_(n,r,s)}return this.interpolate_(n,r,e,s)}getSettings_(){return this.settings||this.DefaultSettings_}copySampleValue_(e){let i=this.resultBuffer,n=this.sampleValues,s=this.valueSize,r=e*s;for(let o=0;o!==s;++o)i[o]=n[r+o];return i}interpolate_(){throw new Error("THREE.Interpolant: Call to abstract method.")}intervalChanged_(){}},Ma=class extends jn{constructor(e,i,n,s){super(e,i,n,s),this._weightPrev=-0,this._offsetPrev=-0,this._weightNext=-0,this._offsetNext=-0,this.DefaultSettings_={endingStart:yc,endingEnd:yc}}intervalChanged_(e,i,n){let s=this.parameterPositions,r=e-2,o=e+1,a=s[r],l=s[o];if(a===void 0)switch(this.getSettings_().endingStart){case xc:r=e,a=2*i-n;break;case _c:r=s.length-2,a=i+s[r]-s[r+1];break;default:r=e,a=n}if(l===void 0)switch(this.getSettings_().endingEnd){case xc:o=e,l=2*n-i;break;case _c:o=1,l=n+s[1]-s[0];break;default:o=e-1,l=i}let c=(n-i)*.5,h=this.valueSize;this._weightPrev=c/(i-a),this._weightNext=c/(l-n),this._offsetPrev=r*h,this._offsetNext=o*h}interpolate_(e,i,n,s){let r=this.resultBuffer,o=this.sampleValues,a=this.valueSize,l=e*a,c=l-a,h=this._offsetPrev,d=this._offsetNext,u=this._weightPrev,f=this._weightNext,g=(n-i)/(s-i),y=g*g,m=y*g,p=-u*m+2*u*y-u*g,x=(1+u)*m+(-1.5-2*u)*y+(-.5+u)*g+1,E=(-1-f)*m+(1.5+f)*y+.5*g,_=f*m-f*y;for(let T=0;T!==a;++T)r[T]=p*o[h+T]+x*o[c+T]+E*o[l+T]+_*o[d+T];return r}},wa=class extends jn{constructor(e,i,n,s){super(e,i,n,s)}interpolate_(e,i,n,s){let r=this.resultBuffer,o=this.sampleValues,a=this.valueSize,l=e*a,c=l-a,h=(n-i)/(s-i),d=1-h;for(let u=0;u!==a;++u)r[u]=o[c+u]*d+o[l+u]*h;return r}},Ta=class extends jn{constructor(e,i,n,s){super(e,i,n,s)}interpolate_(e){return this.copySampleValue_(e-1)}},Ea=class extends jn{interpolate_(e,i,n,s){let r=this.resultBuffer,o=this.sampleValues,a=this.valueSize,l=e*a,c=l-a,h=this.inTangents,d=this.outTangents;if(!h||!d){let g=(n-i)/(s-i),y=1-g;for(let m=0;m!==a;++m)r[m]=o[c+m]*y+o[l+m]*g;return r}let u=a*2,f=e-1;for(let g=0;g!==a;++g){let y=o[c+g],m=o[l+g],p=f*u+g*2,x=d[p],E=d[p+1],_=e*u+g*2,T=h[_],w=h[_+1],v=ev(n,i,x,T,s);r[g]=Vd(v,y,E,w,m)}return r}};function Vd(t,e,i,n,s){let r=1-t;return r*r*r*e+3*r*r*t*i+3*r*t*t*n+t*t*t*s}function Q0(t,e,i,n,s){let r=1-t;return 3*r*r*(i-e)+6*r*t*(n-i)+3*t*t*(s-n)}function ev(t,e,i,n,s){let r=(t-e)/(s-e);for(let o=0;o<8;o++){let a=Vd(r,e,i,n,s)-t;if(Math.abs(a)<1e-10)break;let l=Q0(r,e,i,n,s);if(Math.abs(l)<1e-10)break;r=Math.max(0,Math.min(1,r-a/l))}return r}var Ni=class{constructor(e,i,n,s){if(e===void 0)throw new Error("THREE.KeyframeTrack: track name is undefined");if(i===void 0||i.length===0)throw new Error("THREE.KeyframeTrack: no keyframes in track named "+e);this.name=e,this.times=Vs(i,this.TimeBufferType),this.values=Vs(n,this.ValueBufferType),this.setInterpolation(s||this.DefaultInterpolation)}static toJSON(e){let i=e.constructor,n;if(i.toJSON!==this.toJSON)n=i.toJSON(e);else{n={name:e.name,times:Vs(e.times,Array),values:Vs(e.values,Array)};let s=e.getInterpolation();s!==e.DefaultInterpolation&&(n.interpolation=s),ia(e.settings)&&(n.settings={inTangents:Vs(e.settings.inTangents,Array),outTangents:Vs(e.settings.outTangents,Array)})}return n.type=e.ValueTypeName,n}InterpolantFactoryMethodDiscrete(e){return new Ta(this.times,this.values,this.getValueSize(),e)}InterpolantFactoryMethodLinear(e){return new wa(this.times,this.values,this.getValueSize(),e)}InterpolantFactoryMethodSmooth(e){return new Ma(this.times,this.values,this.getValueSize(),e)}InterpolantFactoryMethodBezier(e){let i=new Ea(this.times,this.values,this.getValueSize(),e);return this.settings&&(i.inTangents=this.settings.inTangents,i.outTangents=this.settings.outTangents),i}setInterpolation(e){let i;switch(e){case _s:i=this.InterpolantFactoryMethodDiscrete;break;case Ks:i=this.InterpolantFactoryMethodLinear;break;case ra:i=this.InterpolantFactoryMethodSmooth;break;case vc:i=this.InterpolantFactoryMethodBezier;break}if(i===void 0){let n="unsupported interpolation for "+this.ValueTypeName+" keyframe track named "+this.name;if(this.createInterpolant===void 0)if(e!==this.DefaultInterpolation)this.setInterpolation(this.DefaultInterpolation);else throw new Error(n);return Ne("KeyframeTrack:",n),this}return this.createInterpolant=i,this}getInterpolation(){switch(this.createInterpolant){case this.InterpolantFactoryMethodDiscrete:return _s;case this.InterpolantFactoryMethodLinear:return Ks;case this.InterpolantFactoryMethodSmooth:return ra;case this.InterpolantFactoryMethodBezier:return vc}}getValueSize(){return this.values.length/this.times.length}shift(e){if(e!==0){let i=this.times;for(let n=0,s=i.length;n!==s;++n)i[n]+=e;ia(this.settings)&&($u(this.settings.inTangents,e),$u(this.settings.outTangents,e))}return this}scale(e){if(e!==1){let i=this.times;for(let n=0,s=i.length;n!==s;++n)i[n]*=e;ia(this.settings)&&(Ju(this.settings.inTangents,e),Ju(this.settings.outTangents,e))}return this}trim(e,i){let n=this.times,s=n.length,r=0,o=s-1;for(;r!==s&&n[r]<e;)++r;for(;o!==-1&&n[o]>i;)--o;if(++o,r!==0||o!==s){r>=o&&(o=Math.max(o,1),r=o-1);let a=this.getValueSize();this.times=n.slice(r,o),this.values=this.values.slice(r*a,o*a)}return this}validate(){let e=!0,i=this.getValueSize();i-Math.floor(i)!==0&&(Fe("KeyframeTrack: Invalid value size in track.",this),e=!1);let n=this.times,s=this.values,r=n.length;r===0&&(Fe("KeyframeTrack: Track is empty.",this),e=!1);let o=null;for(let a=0;a!==r;a++){let l=n[a];if(typeof l=="number"&&isNaN(l)){Fe("KeyframeTrack: Time is not a valid number.",this,a,l),e=!1;break}if(o!==null&&o>l){Fe("KeyframeTrack: Out of order keys.",this,a,l,o),e=!1;break}o=l}if(s!==void 0&&g0(s))for(let a=0,l=s.length;a!==l;++a){let c=s[a];if(isNaN(c)){Fe("KeyframeTrack: Value is not a valid number.",this,a,c),e=!1;break}}return e}optimize(){let e=this.times.slice(),i=this.values.slice(),n=this.getValueSize(),s=this.getInterpolation()===ra,r=e.length-1,o=1;for(let a=1;a<r;++a){let l=!1,c=e[a],h=e[a+1];if(c!==h&&(a!==1||c!==e[0]))if(s)l=!0;else{let d=a*n,u=d-n,f=d+n;for(let g=0;g!==n;++g){let y=i[d+g];if(y!==i[u+g]||y!==i[f+g]){l=!0;break}}}if(l){if(a!==o){e[o]=e[a];let d=a*n,u=o*n;for(let f=0;f!==n;++f)i[u+f]=i[d+f]}++o}}if(r>0){e[o]=e[r];for(let a=r*n,l=o*n,c=0;c!==n;++c)i[l+c]=i[a+c];++o}return o!==e.length?(this.times=e.slice(0,o),this.values=i.slice(0,o*n)):(this.times=e,this.values=i),this}clone(){let e=this.times.slice(),i=this.values.slice(),n=this.constructor,s=new n(this.name,e,i);return s.createInterpolant=this.createInterpolant,ia(this.settings)&&(s.settings={inTangents:this.settings.inTangents.slice(),outTangents:this.settings.outTangents.slice()}),s}};function $u(t,e){for(let i=0,n=t.length;i!==n;i+=2)t[i]+=e}function Ju(t,e){for(let i=0,n=t.length;i!==n;i+=2)t[i]*=e}Ni.prototype.ValueTypeName="";Ni.prototype.TimeBufferType=Float32Array;Ni.prototype.ValueBufferType=Float32Array;Ni.prototype.DefaultInterpolation=Ks;var Kn=class extends Ni{constructor(e,i,n){super(e,i,n)}};Kn.prototype.ValueTypeName="bool";Kn.prototype.ValueBufferType=Array;Kn.prototype.DefaultInterpolation=_s;Kn.prototype.InterpolantFactoryMethodLinear=void 0;Kn.prototype.InterpolantFactoryMethodSmooth=void 0;var Aa=class extends Ni{constructor(e,i,n,s){super(e,i,n,s)}};Aa.prototype.ValueTypeName="color";var Ra=class extends Ni{constructor(e,i,n,s){super(e,i,n,s)}};Ra.prototype.ValueTypeName="number";var Ca=class extends jn{constructor(e,i,n,s){super(e,i,n,s)}interpolate_(e,i,n,s){let r=this.resultBuffer,o=this.sampleValues,a=this.valueSize,l=(n-i)/(s-i),c=e*a;for(let h=c+a;c!==h;c+=4)vi.slerpFlat(r,0,o,c-a,o,c,l);return r}},Kr=class extends Ni{constructor(e,i,n,s){super(e,i,n,s)}InterpolantFactoryMethodLinear(e){return new Ca(this.times,this.values,this.getValueSize(),e)}};Kr.prototype.ValueTypeName="quaternion";Kr.prototype.InterpolantFactoryMethodSmooth=void 0;var $n=class extends Ni{constructor(e,i,n){super(e,i,n)}};$n.prototype.ValueTypeName="string";$n.prototype.ValueBufferType=Array;$n.prototype.DefaultInterpolation=_s;$n.prototype.InterpolantFactoryMethodLinear=void 0;$n.prototype.InterpolantFactoryMethodSmooth=void 0;var Pa=class extends Ni{constructor(e,i,n,s){super(e,i,n,s)}};Pa.prototype.ValueTypeName="vector";var Ia=class{constructor(e,i,n){let s=this,r=!1,o=0,a=0,l,c=[];this.onStart=void 0,this.onLoad=e,this.onProgress=i,this.onError=n,this._abortController=null,this.itemStart=function(h){a++,r===!1&&s.onStart!==void 0&&s.onStart(h,o,a),r=!0},this.itemEnd=function(h){o++,s.onProgress!==void 0&&s.onProgress(h,o,a),o===a&&(r=!1,s.onLoad!==void 0&&s.onLoad())},this.itemError=function(h){s.onError!==void 0&&s.onError(h)},this.resolveURL=function(h){return h=h.normalize("NFC"),l?l(h):h},this.setURLModifier=function(h){return l=h,this},this.addHandler=function(h,d){return c.push(h,d),this},this.removeHandler=function(h){let d=c.indexOf(h);return d!==-1&&c.splice(d,2),this},this.getHandler=function(h){for(let d=0,u=c.length;d<u;d+=2){let f=c[d],g=c[d+1];if(f.global&&(f.lastIndex=0),f.test(h))return g}return null},this.abort=function(){return this.abortController.abort(),this._abortController=null,this}}get abortController(){return this._abortController||(this._abortController=new AbortController),this._abortController}},Gd=new Ia,Da=class{constructor(e){this.manager=e!==void 0?e:Gd,this.crossOrigin="anonymous",this.withCredentials=!1,this.path="",this.resourcePath="",this.requestHeader={},this.priority="auto",this.cache="default",typeof __THREE_DEVTOOLS__<"u"&&__THREE_DEVTOOLS__.dispatchEvent(new CustomEvent("observe",{detail:this}))}load(){}loadAsync(e,i){let n=this;return new Promise(function(s,r){n.load(e,s,i,r)})}parse(){}setCrossOrigin(e){return this.crossOrigin=e,this}setWithCredentials(e){return this.withCredentials=e,this}setPath(e){return this.path=e,this}setResourcePath(e){return this.resourcePath=e,this}setRequestHeader(e){return this.requestHeader=e,this}setPriority(e){return this.priority=e,this}setCache(e){return this.cache=e,this}abort(){return this}};Da.DEFAULT_MATERIAL_NAME="__DEFAULT";var rr=class extends Qt{static registerNode(e){this.prototype._lightNode=e}constructor(e,i=1){super(),this.isLight=!0,this.type="Light",this.color=new L(e),this.intensity=i}copy(e,i){return super.copy(e,i),this.color.copy(e.color),this.intensity=e.intensity,this}toJSON(e){let i=super.toJSON(e);return i.object.color=this.color.getHex(),i.object.intensity=this.intensity,i}};var gc=new at,Qu=new P,ed=new P,$r=class{constructor(e){this.camera=e,this.intensity=1,this.bias=0,this.biasNode=null,this.normalBias=0,this.radius=1,this.blurSamples=8,this.mapSize=new oe(512,512),this.mapType=li,this.map=null,this.mapPass=null,this.matrix=new at,this.autoUpdate=!0,this.needsUpdate=!1,this._frustum=new qn,this._frameExtents=new oe(1,1),this._viewportCount=1,this._viewports=[new yt(0,0,1,1)]}getViewportCount(){return this._viewportCount}getCamera(){return this.camera}getFrustum(){return this._frustum}updateMatrices(e){let i=this.camera;Qu.setFromMatrixPosition(e.matrixWorld),i.position.copy(Qu),ed.setFromMatrixPosition(e.target.matrixWorld),i.lookAt(ed),i.updateMatrixWorld(),this._updateMatrix(i,this.matrix,this._frustum)}_updateMatrix(e,i,n,s){gc.multiplyMatrices(e.projectionMatrix,e.matrixWorldInverse),n.setFromProjectionMatrix(gc,e.coordinateSystem,e.reversedDepth);let r=this._frameExtents,o=s?s.z/r.x:1,a=s?s.w/r.y:1,l=s?s.x/r.x:0,c=s?s.y/r.y:0;e.coordinateSystem===$s||e.reversedDepth?i.set(.5*o,0,0,.5*o+l,0,.5*a,0,.5*a+c,0,0,1,0,0,0,0,1):i.set(.5*o,0,0,.5*o+l,0,.5*a,0,.5*a+c,0,0,.5,.5,0,0,0,1),i.multiply(gc)}getViewport(e){return this._viewports[e]}getFrameExtents(){return this._frameExtents}dispose(){this.map&&this.map.dispose(),this.mapPass&&this.mapPass.dispose()}copy(e){return this.camera=e.camera.clone(),this.intensity=e.intensity,this.bias=e.bias,this.radius=e.radius,this.autoUpdate=e.autoUpdate,this.needsUpdate=e.needsUpdate,this.normalBias=e.normalBias,this.blurSamples=e.blurSamples,this.mapSize.copy(e.mapSize),this.mapType=e.mapType,this.biasNode=e.biasNode,this}clone(){return new this.constructor().copy(this)}toJSON(){let e={};return e.intensity=this.intensity,e.bias=this.bias,e.normalBias=this.normalBias,e.radius=this.radius,e.blurSamples=this.blurSamples,e.mapSize=this.mapSize.toArray(),e.mapType=this.mapType,e.camera=this.camera.toJSON(!1).object,delete e.camera.matrix,e}},na=new P,sa=new vi,tn=new P,Jr=class extends Qt{constructor(){super(),this.isCamera=!0,this.type="Camera",this.matrixWorldInverse=new at,this.projectionMatrix=new at,this.projectionMatrixInverse=new at,this.coordinateSystem=Vi,this._reversedDepth=!1}get reversedDepth(){return this._reversedDepth}copy(e,i){return super.copy(e,i),this.matrixWorldInverse.copy(e.matrixWorldInverse),this.projectionMatrix.copy(e.projectionMatrix),this.projectionMatrixInverse.copy(e.projectionMatrixInverse),this.coordinateSystem=e.coordinateSystem,this}getWorldDirection(e){return super.getWorldDirection(e).negate()}updateMatrixWorld(e){super.updateMatrixWorld(e),this.matrixWorld.decompose(na,sa,tn),tn.x===1&&tn.y===1&&tn.z===1?this.matrixWorldInverse.copy(this.matrixWorld).invert():this.matrixWorldInverse.compose(na,sa,tn.set(1,1,1)).invert()}updateWorldMatrix(e,i,n=!1){super.updateWorldMatrix(e,i,n),this.matrixWorld.decompose(na,sa,tn),tn.x===1&&tn.y===1&&tn.z===1?this.matrixWorldInverse.copy(this.matrixWorld).invert():this.matrixWorldInverse.compose(na,sa,tn.set(1,1,1)).invert()}clone(){return new this.constructor().copy(this)}},On=new P,td=new oe,id=new oe,ai=class extends Jr{constructor(e=50,i=1,n=.1,s=2e3){super(),this.isPerspectiveCamera=!0,this.type="PerspectiveCamera",this.fov=e,this.zoom=1,this.near=n,this.far=s,this.focus=10,this.aspect=i,this.view=null,this.filmGauge=35,this.filmOffset=0,this.updateProjectionMatrix()}copy(e,i){return super.copy(e,i),this.fov=e.fov,this.zoom=e.zoom,this.near=e.near,this.far=e.far,this.focus=e.focus,this.aspect=e.aspect,this.view=e.view===null?null:Object.assign({},e.view),this.filmGauge=e.filmGauge,this.filmOffset=e.filmOffset,this}setFocalLength(e){let i=.5*this.getFilmHeight()/e;this.fov=Qs*2*Math.atan(i),this.updateProjectionMatrix()}getFocalLength(){let e=Math.tan(Xs*.5*this.fov);return .5*this.getFilmHeight()/e}getEffectiveFOV(){return Qs*2*Math.atan(Math.tan(Xs*.5*this.fov)/this.zoom)}getFilmWidth(){return this.filmGauge*Math.min(this.aspect,1)}getFilmHeight(){return this.filmGauge/Math.max(this.aspect,1)}getViewBounds(e,i,n){On.set(-1,-1,.5).applyMatrix4(this.projectionMatrixInverse),i.set(On.x,On.y).multiplyScalar(-e/On.z),On.set(1,1,.5).applyMatrix4(this.projectionMatrixInverse),n.set(On.x,On.y).multiplyScalar(-e/On.z)}getViewSize(e,i){return this.getViewBounds(e,td,id),i.subVectors(id,td)}setViewOffset(e,i,n,s,r,o){this.aspect=e/i,this.view===null&&(this.view={enabled:!0,fullWidth:1,fullHeight:1,offsetX:0,offsetY:0,width:1,height:1}),this.view.enabled=!0,this.view.fullWidth=e,this.view.fullHeight=i,this.view.offsetX=n,this.view.offsetY=s,this.view.width=r,this.view.height=o,this.updateProjectionMatrix()}clearViewOffset(){this.view!==null&&(this.view.enabled=!1),this.updateProjectionMatrix()}updateProjectionMatrix(){let e=this.near,i=e*Math.tan(Xs*.5*this.fov)/this.zoom,n=2*i,s=this.aspect*n,r=-.5*s,o=this.view;if(this.view!==null&&this.view.enabled){let l=o.fullWidth,c=o.fullHeight;r+=o.offsetX*s/l,i-=o.offsetY*n/c,s*=o.width/l,n*=o.height/c}let a=this.filmOffset;a!==0&&(r+=e*a/this.getFilmWidth()),this.projectionMatrix.makePerspective(r,r+s,i,i-n,e,this.far,this.coordinateSystem,this.reversedDepth),this.projectionMatrixInverse.copy(this.projectionMatrix).invert()}toJSON(e){let i=super.toJSON(e);return i.object.fov=this.fov,i.object.zoom=this.zoom,i.object.near=this.near,i.object.far=this.far,i.object.focus=this.focus,i.object.aspect=this.aspect,this.view!==null&&(i.object.view=Object.assign({},this.view)),i.object.filmGauge=this.filmGauge,i.object.filmOffset=this.filmOffset,i}};var Sc=class extends $r{constructor(){super(new ai(90,1,.5,500)),this.isPointLightShadow=!0}},bs=class extends rr{constructor(e,i,n=0,s=2){super(e,i),this.isPointLight=!0,this.type="PointLight",this.distance=n,this.decay=s,this.shadow=new Sc}get power(){return this.intensity*4*Math.PI}set power(e){this.intensity=e/(4*Math.PI)}dispose(){super.dispose(),this.shadow.dispose()}copy(e,i){return super.copy(e,i),this.distance=e.distance,this.decay=e.decay,this.shadow=e.shadow.clone(),this}toJSON(e){let i=super.toJSON(e);return i.object.distance=this.distance,i.object.decay=this.decay,i.object.shadow=this.shadow.toJSON(),i}},Ss=class extends Jr{constructor(e=-1,i=1,n=1,s=-1,r=.1,o=2e3){super(),this.isOrthographicCamera=!0,this.type="OrthographicCamera",this.zoom=1,this.view=null,this.left=e,this.right=i,this.top=n,this.bottom=s,this.near=r,this.far=o,this.updateProjectionMatrix()}copy(e,i){return super.copy(e,i),this.left=e.left,this.right=e.right,this.top=e.top,this.bottom=e.bottom,this.near=e.near,this.far=e.far,this.zoom=e.zoom,this.view=e.view===null?null:Object.assign({},e.view),this}setViewOffset(e,i,n,s,r,o){this.view===null&&(this.view={enabled:!0,fullWidth:1,fullHeight:1,offsetX:0,offsetY:0,width:1,height:1}),this.view.enabled=!0,this.view.fullWidth=e,this.view.fullHeight=i,this.view.offsetX=n,this.view.offsetY=s,this.view.width=r,this.view.height=o,this.updateProjectionMatrix()}clearViewOffset(){this.view!==null&&(this.view.enabled=!1),this.updateProjectionMatrix()}updateProjectionMatrix(){let e=(this.right-this.left)/(2*this.zoom),i=(this.top-this.bottom)/(2*this.zoom),n=(this.right+this.left)/2,s=(this.top+this.bottom)/2,r=n-e,o=n+e,a=s+i,l=s-i;if(this.view!==null&&this.view.enabled){let c=(this.right-this.left)/this.view.fullWidth/this.zoom,h=(this.top-this.bottom)/this.view.fullHeight/this.zoom;r+=c*this.view.offsetX,o=r+c*this.view.width,a-=h*this.view.offsetY,l=a-h*this.view.height}this.projectionMatrix.makeOrthographic(r,o,a,l,this.near,this.far,this.coordinateSystem,this.reversedDepth),this.projectionMatrixInverse.copy(this.projectionMatrix).invert()}toJSON(e){let i=super.toJSON(e);return i.object.zoom=this.zoom,i.object.left=this.left,i.object.right=this.right,i.object.top=this.top,i.object.bottom=this.bottom,i.object.near=this.near,i.object.far=this.far,this.view!==null&&(i.object.view=Object.assign({},this.view)),i}},Mc=class extends $r{constructor(){super(new Ss(-5,5,5,-5,.5,500)),this.isDirectionalLightShadow=!0}},or=class extends rr{constructor(e,i){super(e,i),this.isDirectionalLight=!0,this.type="DirectionalLight",this.position.copy(Qt.DEFAULT_UP),this.updateMatrix(),this.target=new Qt,this.shadow=new Mc}dispose(){super.dispose(),this.shadow.dispose()}copy(e){return super.copy(e),this.target=e.target.clone(),this.shadow=e.shadow.clone(),this}toJSON(e){let i=super.toJSON(e);return i.object.shadow=this.shadow.toJSON(),i.object.target=this.target.uuid,i}},Qr=class extends rr{constructor(e,i){super(e,i),this.isAmbientLight=!0,this.type="AmbientLight"}};var ar=class extends ft{constructor(){super(),this.isInstancedBufferGeometry=!0,this.type="InstancedBufferGeometry",this.instanceCount=1/0}copy(e){return super.copy(e),this.instanceCount=e.instanceCount,this}toJSON(){let e=super.toJSON();return e.instanceCount=this.instanceCount,e.isInstancedBufferGeometry=!0,e}};var Gs=-90,Ws=1,lr=class extends Qt{constructor(e,i,n){super(),this.type="CubeCamera",this.renderTarget=n,this.coordinateSystem=null,this.activeMipmapLevel=0;let s=new ai(Gs,Ws,e,i);s.layers=this.layers,this.add(s);let r=new ai(Gs,Ws,e,i);r.layers=this.layers,this.add(r);let o=new ai(Gs,Ws,e,i);o.layers=this.layers,this.add(o);let a=new ai(Gs,Ws,e,i);a.layers=this.layers,this.add(a);let l=new ai(Gs,Ws,e,i);l.layers=this.layers,this.add(l);let c=new ai(Gs,Ws,e,i);c.layers=this.layers,this.add(c)}updateCoordinateSystem(){let e=this.coordinateSystem,i=this.children.concat(),[n,s,r,o,a,l]=i;for(let c of i)this.remove(c);if(e===Vi)n.up.set(0,1,0),n.lookAt(1,0,0),s.up.set(0,1,0),s.lookAt(-1,0,0),r.up.set(0,0,-1),r.lookAt(0,1,0),o.up.set(0,0,1),o.lookAt(0,-1,0),a.up.set(0,1,0),a.lookAt(0,0,1),l.up.set(0,1,0),l.lookAt(0,0,-1);else if(e===$s)n.up.set(0,-1,0),n.lookAt(-1,0,0),s.up.set(0,-1,0),s.lookAt(1,0,0),r.up.set(0,0,1),r.lookAt(0,1,0),o.up.set(0,0,-1),o.lookAt(0,-1,0),a.up.set(0,-1,0),a.lookAt(0,0,1),l.up.set(0,-1,0),l.lookAt(0,0,-1);else throw new Error("THREE.CubeCamera.updateCoordinateSystem(): Invalid coordinate system: "+e);for(let c of i)this.add(c),c.updateMatrixWorld()}update(e,i){this.parent===null&&this.updateMatrixWorld();let{renderTarget:n,activeMipmapLevel:s}=this;this.coordinateSystem!==e.coordinateSystem&&(this.coordinateSystem=e.coordinateSystem,this.updateCoordinateSystem());let[r,o,a,l,c,h]=this.children,d=e.getRenderTarget(),u=e.getActiveCubeFace(),f=e.getActiveMipmapLevel(),g=e.xr.enabled;e.xr.enabled=!1;let y=n.texture.mipmapsAutoUpdate;n.texture.mipmapsAutoUpdate=!1;let m=!1;e.isWebGLRenderer===!0?m=e.state.buffers.depth.getReversed():m=e.reversedDepthBuffer,e.setRenderTarget(n,0,s),m&&e.autoClear===!1&&e.clearDepth(),e.render(i,r),e.setRenderTarget(n,1,s),m&&e.autoClear===!1&&e.clearDepth(),e.render(i,o),e.setRenderTarget(n,2,s),m&&e.autoClear===!1&&e.clearDepth(),e.render(i,a),e.setRenderTarget(n,3,s),m&&e.autoClear===!1&&e.clearDepth(),e.render(i,l),e.setRenderTarget(n,4,s),m&&e.autoClear===!1&&e.clearDepth(),e.render(i,c),n.texture.mipmapsAutoUpdate=y,e.setRenderTarget(n,5,s),m&&e.autoClear===!1&&e.clearDepth(),e.render(i,h),e.setRenderTarget(d,u,f),e.xr.enabled=g,n.texture.needsPMREMUpdate=!0}},La=class extends ai{constructor(e=[]){super(),this.isArrayCamera=!0,this.isMultiViewCamera=!1,this.cameras=e,this.perCameraFrustumCulled=!1}},eo=class{constructor(){this._previousTime=0,this._currentTime=0,this._startTime=performance.now(),this._delta=0,this._elapsed=0,this._timescale=1,this._document=null,this._pageVisibilityHandler=null}connect(e){this._document=e,e.hidden!==void 0&&(this._pageVisibilityHandler=tv.bind(this),e.addEventListener("visibilitychange",this._pageVisibilityHandler,!1))}disconnect(){this._pageVisibilityHandler!==null&&(this._document.removeEventListener("visibilitychange",this._pageVisibilityHandler),this._pageVisibilityHandler=null),this._document=null}getDelta(){return this._delta/1e3}getElapsed(){return this._elapsed/1e3}getTimescale(){return this._timescale}setTimescale(e){return this._timescale=e,this}reset(){return this._currentTime=performance.now()-this._startTime,this}dispose(){this.disconnect()}update(e){return this._pageVisibilityHandler!==null&&this._document.hidden===!0?this._delta=0:(this._previousTime=this._currentTime,this._currentTime=(e!==void 0?e:performance.now())-this._startTime,this._delta=(this._currentTime-this._previousTime)*this._timescale,this._elapsed+=this._delta),this}};function tv(){this._document.hidden===!1&&this.reset()}var Kc="\\[\\]\\.:\\/",iv=new RegExp("["+Kc+"]","g"),$c="[^"+Kc+"]",nv="[^"+Kc.replace("\\.","")+"]",sv=/((?:WC+[\/:])*)/.source.replace("WC",$c),rv=/(WCOD+)?/.source.replace("WCOD",nv),ov=/(?:\.(WC+)(?:\[(.+)\])?)?/.source.replace("WC",$c),av=/\.(WC+)(?:\[(.+)\])?/.source.replace("WC",$c),lv=new RegExp("^"+sv+rv+ov+av+"$"),cv=["material","materials","bones","map"],wc=class{constructor(e,i,n){let s=n||dt.parseTrackName(i);this._targetGroup=e,this._bindings=e.subscribe_(i,s)}getValue(e,i){this.bind();let n=this._targetGroup.nCachedObjects_,s=this._bindings[n];s!==void 0&&s.getValue(e,i)}setValue(e,i){let n=this._bindings;for(let s=this._targetGroup.nCachedObjects_,r=n.length;s!==r;++s)n[s].setValue(e,i)}bind(){let e=this._bindings;for(let i=this._targetGroup.nCachedObjects_,n=e.length;i!==n;++i)e[i].bind()}unbind(){let e=this._bindings;for(let i=this._targetGroup.nCachedObjects_,n=e.length;i!==n;++i)e[i].unbind()}},dt=class t{constructor(e,i,n){this.path=i,this.parsedPath=n||t.parseTrackName(i),this.node=t.findNode(e,this.parsedPath.nodeName),this.rootNode=e,this.getValue=this._getValue_unbound,this.setValue=this._setValue_unbound}static create(e,i,n){return e&&e.isAnimationObjectGroup?new t.Composite(e,i,n):new t(e,i,n)}static sanitizeNodeName(e){return e.replace(/\s/g,"_").replace(iv,"")}static parseTrackName(e){let i=lv.exec(e);if(i===null)throw new Error("THREE.PropertyBinding: Cannot parse trackName: "+e);let n={nodeName:i[2],objectName:i[3],objectIndex:i[4],propertyName:i[5],propertyIndex:i[6]},s=n.nodeName&&n.nodeName.lastIndexOf(".");if(s!==void 0&&s!==-1){let r=n.nodeName.substring(s+1);cv.indexOf(r)!==-1&&(n.nodeName=n.nodeName.substring(0,s),n.objectName=r)}if(n.propertyName===null||n.propertyName.length===0)throw new Error("THREE.PropertyBinding: can not parse propertyName from trackName: "+e);return n}static findNode(e,i){if(i===void 0||i===""||i==="."||i===-1||i===e.name||i===e.uuid)return e;if(e.skeleton){let n=e.skeleton.getBoneByName(i);if(n!==void 0)return n}if(e.children){let n=function(r){for(let o=0;o<r.length;o++){let a=r[o];if(a.name===i||a.uuid===i)return a;let l=n(a.children);if(l)return l}return null},s=n(e.children);if(s)return s}return null}_getValue_unavailable(){}_setValue_unavailable(){}_getValue_direct(e,i){e[i]=this.targetObject[this.propertyName]}_getValue_array(e,i){let n=this.resolvedProperty;for(let s=0,r=n.length;s!==r;++s)e[i++]=n[s]}_getValue_arrayElement(e,i){e[i]=this.resolvedProperty[this.propertyIndex]}_getValue_toArray(e,i){this.resolvedProperty.toArray(e,i)}_setValue_direct(e,i){this.targetObject[this.propertyName]=e[i]}_setValue_direct_setNeedsUpdate(e,i){this.targetObject[this.propertyName]=e[i],this.targetObject.needsUpdate=!0}_setValue_direct_setMatrixWorldNeedsUpdate(e,i){this.targetObject[this.propertyName]=e[i],this.targetObject.matrixWorldNeedsUpdate=!0}_setValue_array(e,i){let n=this.resolvedProperty;for(let s=0,r=n.length;s!==r;++s)n[s]=e[i++]}_setValue_array_setNeedsUpdate(e,i){let n=this.resolvedProperty;for(let s=0,r=n.length;s!==r;++s)n[s]=e[i++];this.targetObject.needsUpdate=!0}_setValue_array_setMatrixWorldNeedsUpdate(e,i){let n=this.resolvedProperty;for(let s=0,r=n.length;s!==r;++s)n[s]=e[i++];this.targetObject.matrixWorldNeedsUpdate=!0}_setValue_arrayElement(e,i){this.resolvedProperty[this.propertyIndex]=e[i]}_setValue_arrayElement_setNeedsUpdate(e,i){this.resolvedProperty[this.propertyIndex]=e[i],this.targetObject.needsUpdate=!0}_setValue_arrayElement_setMatrixWorldNeedsUpdate(e,i){this.resolvedProperty[this.propertyIndex]=e[i],this.targetObject.matrixWorldNeedsUpdate=!0}_setValue_fromArray(e,i){this.resolvedProperty.fromArray(e,i)}_setValue_fromArray_setNeedsUpdate(e,i){this.resolvedProperty.fromArray(e,i),this.targetObject.needsUpdate=!0}_setValue_fromArray_setMatrixWorldNeedsUpdate(e,i){this.resolvedProperty.fromArray(e,i),this.targetObject.matrixWorldNeedsUpdate=!0}_getValue_unbound(e,i){this.bind(),this.getValue(e,i)}_setValue_unbound(e,i){this.bind(),this.setValue(e,i)}bind(){let e=this.node,i=this.parsedPath,n=i.objectName,s=i.propertyName,r=i.propertyIndex;if(e||(e=t.findNode(this.rootNode,i.nodeName),this.node=e),this.getValue=this._getValue_unavailable,this.setValue=this._setValue_unavailable,!e){Ne("PropertyBinding: No target node found for track: "+this.path+".");return}if(n){let c=i.objectIndex;switch(n){case"materials":if(!e.material){Fe("PropertyBinding: Can not bind to material as node does not have a material.",this);return}if(!e.material.materials){Fe("PropertyBinding: Can not bind to material.materials as node.material does not have a materials array.",this);return}e=e.material.materials;break;case"bones":if(!e.skeleton){Fe("PropertyBinding: Can not bind to bones as node does not have a skeleton.",this);return}e=e.skeleton.bones;for(let h=0;h<e.length;h++)if(e[h].name===c){c=h;break}break;case"map":if("map"in e){e=e.map;break}if(!e.material){Fe("PropertyBinding: Can not bind to material as node does not have a material.",this);return}if(!e.material.map){Fe("PropertyBinding: Can not bind to material.map as node.material does not have a map.",this);return}e=e.material.map;break;default:if(e[n]===void 0){Fe("PropertyBinding: Can not bind to objectName of node undefined.",this);return}e=e[n]}if(c!==void 0){if(e[c]===void 0){Fe("PropertyBinding: Trying to bind to objectIndex of objectName, but is undefined.",this,e);return}e=e[c]}}let o=e[s];if(o===void 0){let c=i.nodeName;Fe("PropertyBinding: Trying to update property for track: "+c+"."+s+" but it wasn't found.",e);return}let a=this.Versioning.None;this.targetObject=e,e.isMaterial===!0?a=this.Versioning.NeedsUpdate:e.isObject3D===!0&&(a=this.Versioning.MatrixWorldNeedsUpdate);let l=this.BindingType.Direct;if(r!==void 0){if(s==="morphTargetInfluences"){if(!e.geometry){Fe("PropertyBinding: Can not bind to morphTargetInfluences because node does not have a geometry.",this);return}if(!e.geometry.morphAttributes){Fe("PropertyBinding: Can not bind to morphTargetInfluences because node does not have a geometry.morphAttributes.",this);return}e.morphTargetDictionary[r]!==void 0&&(r=e.morphTargetDictionary[r])}l=this.BindingType.ArrayElement,this.resolvedProperty=o,this.propertyIndex=r}else o.fromArray!==void 0&&o.toArray!==void 0?(l=this.BindingType.HasFromToArray,this.resolvedProperty=o):Array.isArray(o)?(l=this.BindingType.EntireArray,this.resolvedProperty=o):this.propertyName=s;this.getValue=this.GetterByBindingType[l],this.setValue=this.SetterByBindingTypeAndVersioning[l][a]}unbind(){this.node=null,this.getValue=this._getValue_unbound,this.setValue=this._setValue_unbound}};dt.Composite=wc;dt.prototype.BindingType={Direct:0,EntireArray:1,ArrayElement:2,HasFromToArray:3};dt.prototype.Versioning={None:0,NeedsUpdate:1,MatrixWorldNeedsUpdate:2};dt.prototype.GetterByBindingType=[dt.prototype._getValue_direct,dt.prototype._getValue_array,dt.prototype._getValue_arrayElement,dt.prototype._getValue_toArray];dt.prototype.SetterByBindingTypeAndVersioning=[[dt.prototype._setValue_direct,dt.prototype._setValue_direct_setNeedsUpdate,dt.prototype._setValue_direct_setMatrixWorldNeedsUpdate],[dt.prototype._setValue_array,dt.prototype._setValue_array_setNeedsUpdate,dt.prototype._setValue_array_setMatrixWorldNeedsUpdate],[dt.prototype._setValue_arrayElement,dt.prototype._setValue_arrayElement_setNeedsUpdate,dt.prototype._setValue_arrayElement_setMatrixWorldNeedsUpdate],[dt.prototype._setValue_fromArray,dt.prototype._setValue_fromArray_setNeedsUpdate,dt.prototype._setValue_fromArray_setMatrixWorldNeedsUpdate]];var o1=new Float32Array(1);var W=class t{constructor(e){this.value=e}clone(){return new t(this.value.clone===void 0?this.value:this.value.clone())}};var nd=new at,Ms=class{constructor(e,i,n=0,s=1/0){this.ray=new Sn(e,i),this.near=n,this.far=s,this.camera=null,this.layers=new tr,this.params={Mesh:{},Line:{threshold:1},LOD:{},Points:{threshold:1},Sprite:{}}}set(e,i){this.ray.set(e,i)}setFromCamera(e,i){i.isPerspectiveCamera?(this.ray.origin.setFromMatrixPosition(i.matrixWorld),this.ray.direction.set(e.x,e.y,.5).unproject(i).sub(this.ray.origin).normalize(),this.camera=i):i.isOrthographicCamera?(this.ray.origin.set(e.x,e.y,i.projectionMatrix.elements[14]).unproject(i),this.ray.direction.set(0,0,-1).transformDirection(i.matrixWorld),this.camera=i):Fe("Raycaster: Unsupported camera type: "+i.type)}setFromXRController(e){return nd.identity().extractRotation(e.matrixWorld),this.ray.origin.setFromMatrixPosition(e.matrixWorld),this.ray.direction.set(0,0,-1).applyMatrix4(nd),this}intersectObject(e,i=!0,n=[]){return Tc(e,this,n,i),n.sort(sd),n}intersectObjects(e,i=!0,n=[]){for(let s=0,r=e.length;s<r;s++)Tc(e[s],this,n,i);return n.sort(sd),n}};function sd(t,e){return t.distance-e.distance}function Tc(t,e,i,n){let s=!0;if(t.layers.test(e.layers)&&t.raycast(e,i)===!1&&(s=!1),s===!0&&n===!0){let r=t.children;for(let o=0,a=r.length;o<a;o++)Tc(r[o],e,i,!0)}}var ji=class{constructor(e=!0){this.autoStart=e,this.startTime=0,this.oldTime=0,this.elapsedTime=0,this.running=!1,Ne("Clock: This module has been deprecated. Please use THREE.Timer instead.")}start(){this.startTime=performance.now(),this.oldTime=this.startTime,this.elapsedTime=0,this.running=!0}stop(){this.getElapsedTime(),this.running=!1,this.autoStart=!1}getElapsedTime(){return this.getDelta(),this.elapsedTime}getDelta(){let e=0;if(this.autoStart&&!this.running)return this.start(),0;if(this.running){let i=performance.now();e=(i-this.oldTime)/1e3,this.oldTime=i,this.elapsedTime+=e}return e}},cr=class{constructor(e=1,i=0,n=0){this.radius=e,this.phi=i,this.theta=n}set(e,i,n){return this.radius=e,this.phi=i,this.theta=n,this}copy(e){return this.radius=e.radius,this.phi=e.phi,this.theta=e.theta,this}makeSafe(){return this.phi=je(this.phi,1e-6,Math.PI-1e-6),this}setFromVector3(e){return this.setFromCartesianCoords(e.x,e.y,e.z)}setFromCartesianCoords(e,i,n){return this.radius=Math.sqrt(e*e+i*i+n*n),this.radius===0?(this.theta=0,this.phi=0):(this.theta=Math.atan2(e,n),this.phi=Math.acos(je(i/this.radius,-1,1))),this}clone(){return new this.constructor().copy(this)}};var Ec=class{static{this.prototype.isMatrix2=!0}constructor(e,i,n,s){this.elements=[1,0,0,1],e!==void 0&&this.set(e,i,n,s)}identity(){return this.set(1,0,0,1),this}fromArray(e,i=0){for(let n=0;n<4;n++)this.elements[n]=e[n+i];return this}set(e,i,n,s){let r=this.elements;return r[0]=e,r[2]=i,r[1]=n,r[3]=s,this}};var to=class extends Zi{constructor(e,i=null){super(),this.object=e,this.domElement=i,this.enabled=!0,this.state=-1,this.keys={},this.mouseButtons={LEFT:null,MIDDLE:null,RIGHT:null},this.touches={ONE:null,TWO:null}}connect(e){this.domElement!==null&&this.disconnect(),this.domElement=e}disconnect(){}dispose(){}update(){}};function Jc(t,e,i,n){let s=hv(n);switch(i){case zc:return t*e;case co:return t*e/s.components*s.byteLength;case Ha:return t*e/s.components*s.byteLength;case es:return t*e*2/s.components*s.byteLength;case Va:return t*e*2/s.components*s.byteLength;case Oc:return t*e*3/s.components*s.byteLength;case ki:return t*e*4/s.components*s.byteLength;case Ga:return t*e*4/s.components*s.byteLength;case ho:case uo:return Math.floor((t+3)/4)*Math.floor((e+3)/4)*8;case fo:case po:return Math.floor((t+3)/4)*Math.floor((e+3)/4)*16;case Xa:case Ya:return Math.max(t,16)*Math.max(e,8)/4;case Wa:case qa:return Math.max(t,8)*Math.max(e,8)/2;case Za:case ja:case $a:case Ja:return Math.floor((t+3)/4)*Math.floor((e+3)/4)*8;case Ka:case mo:case Qa:return Math.floor((t+3)/4)*Math.floor((e+3)/4)*16;case el:return Math.floor((t+3)/4)*Math.floor((e+3)/4)*16;case tl:return Math.floor((t+4)/5)*Math.floor((e+3)/4)*16;case il:return Math.floor((t+4)/5)*Math.floor((e+4)/5)*16;case nl:return Math.floor((t+5)/6)*Math.floor((e+4)/5)*16;case sl:return Math.floor((t+5)/6)*Math.floor((e+5)/6)*16;case rl:return Math.floor((t+7)/8)*Math.floor((e+4)/5)*16;case ol:return Math.floor((t+7)/8)*Math.floor((e+5)/6)*16;case al:return Math.floor((t+7)/8)*Math.floor((e+7)/8)*16;case ll:return Math.floor((t+9)/10)*Math.floor((e+4)/5)*16;case cl:return Math.floor((t+9)/10)*Math.floor((e+5)/6)*16;case hl:return Math.floor((t+9)/10)*Math.floor((e+7)/8)*16;case ul:return Math.floor((t+9)/10)*Math.floor((e+9)/10)*16;case dl:return Math.floor((t+11)/12)*Math.floor((e+9)/10)*16;case fl:return Math.floor((t+11)/12)*Math.floor((e+11)/12)*16;case pl:case ml:case gl:return Math.ceil(t/4)*Math.ceil(e/4)*16;case vl:case yl:return Math.ceil(t/4)*Math.ceil(e/4)*8;case go:case xl:return Math.ceil(t/4)*Math.ceil(e/4)*16}throw new Error(`Unable to determine texture byte length for ${i} format.`)}function hv(t){switch(t){case li:case Uc:return{byteLength:1,components:1};case pr:case Nc:case Ot:return{byteLength:2,components:1};case Oa:case Ba:return{byteLength:2,components:4};case Ki:case za:case $i:return{byteLength:4,components:1};case kc:case Fc:return{byteLength:4,components:3}}throw new Error(`THREE.TextureUtils: Unknown texture type ${t}.`)}typeof __THREE_DEVTOOLS__<"u"&&__THREE_DEVTOOLS__.dispatchEvent(new CustomEvent("register",{detail:{revision:"187"}}));typeof window<"u"&&(window.__THREE__?Ne("WARNING: Multiple instances of Three.js being imported."):window.__THREE__="187");function df(){let t=null,e=!1,i=null,n=null;function s(r,o){n=t.requestAnimationFrame(s),i(r,o)}return{start:function(){e!==!0&&i!==null&&t!==null&&(n=t.requestAnimationFrame(s),e=!0)},stop:function(){t!==null&&t.cancelAnimationFrame(n),e=!1},setAnimationLoop:function(r){i=r},setContext:function(r){t=r}}}function uv(t){let e=new WeakMap;function i(a,l){let c=a.array,h=a.usage,d=c.byteLength,u=t.createBuffer();t.bindBuffer(l,u),t.bufferData(l,c,h),a.onUploadCallback();let f;if(c instanceof Float32Array)f=t.FLOAT;else if(typeof Float16Array<"u"&&c instanceof Float16Array)f=t.HALF_FLOAT;else if(c instanceof Uint16Array)a.isFloat16BufferAttribute?f=t.HALF_FLOAT:f=t.UNSIGNED_SHORT;else if(c instanceof Int16Array)f=t.SHORT;else if(c instanceof Uint32Array)f=t.UNSIGNED_INT;else if(c instanceof Int32Array)f=t.INT;else if(c instanceof Int8Array)f=t.BYTE;else if(c instanceof Uint8Array)f=t.UNSIGNED_BYTE;else if(c instanceof Uint8ClampedArray)f=t.UNSIGNED_BYTE;else throw new Error("THREE.WebGLAttributes: Unsupported buffer data format: "+c);return{buffer:u,type:f,bytesPerElement:c.BYTES_PER_ELEMENT,version:a.version,size:d}}function n(a,l,c){let h=l.array,d=l.updateRanges;if(t.bindBuffer(c,a),d.length===0)t.bufferSubData(c,0,h);else{d.sort((f,g)=>f.start-g.start);let u=0;for(let f=1;f<d.length;f++){let g=d[u],y=d[f];y.start<=g.start+g.count+1?g.count=Math.max(g.count,y.start+y.count-g.start):(++u,d[u]=y)}d.length=u+1;for(let f=0,g=d.length;f<g;f++){let y=d[f];t.bufferSubData(c,y.start*h.BYTES_PER_ELEMENT,h,y.start,y.count)}l.clearUpdateRanges()}l.onUploadCallback()}function s(a){return a.isInterleavedBufferAttribute&&(a=a.data),e.get(a)}function r(a){a.isInterleavedBufferAttribute&&(a=a.data);let l=e.get(a);l&&(t.deleteBuffer(l.buffer),e.delete(a))}function o(a,l){if(a.isInterleavedBufferAttribute&&(a=a.data),a.isGLBufferAttribute){let h=e.get(a);(!h||h.version<a.version)&&e.set(a,{buffer:a.buffer,type:a.type,bytesPerElement:a.elementSize,version:a.version});return}let c=e.get(a);if(c===void 0)e.set(a,i(a,l));else if(c.version<a.version){if(c.size!==a.array.byteLength)throw new Error("THREE.WebGLAttributes: The size of the buffer attribute's array buffer does not match the original size. Resizing buffer attributes is not supported.");n(c.buffer,a,l),c.version=a.version}}return{get:s,remove:r,update:o}}var dv=`#ifdef USE_ALPHAHASH
	if ( diffuseColor.a < getAlphaHashThreshold( vPosition ) ) discard;
#endif`,fv=`#ifdef USE_ALPHAHASH
	const float ALPHA_HASH_SCALE = 0.05;
	float hash2D( vec2 value ) {
		return fract( 1.0e4 * sin( 17.0 * value.x + 0.1 * value.y ) * ( 0.1 + abs( sin( 13.0 * value.y + value.x ) ) ) );
	}
	float hash3D( vec3 value ) {
		return hash2D( vec2( hash2D( value.xy ), value.z ) );
	}
	float getAlphaHashThreshold( vec3 position ) {
		float maxDeriv = max(
			length( dFdx( position.xyz ) ),
			length( dFdy( position.xyz ) )
		);
		float pixScale = 1.0 / ( ALPHA_HASH_SCALE * maxDeriv );
		vec2 pixScales = vec2(
			exp2( floor( log2( pixScale ) ) ),
			exp2( ceil( log2( pixScale ) ) )
		);
		vec2 alpha = vec2(
			hash3D( floor( pixScales.x * position.xyz ) ),
			hash3D( floor( pixScales.y * position.xyz ) )
		);
		float lerpFactor = fract( log2( pixScale ) );
		float x = ( 1.0 - lerpFactor ) * alpha.x + lerpFactor * alpha.y;
		float a = min( lerpFactor, 1.0 - lerpFactor );
		vec3 cases = vec3(
			x * x / ( 2.0 * a * ( 1.0 - a ) ),
			( x - 0.5 * a ) / ( 1.0 - a ),
			1.0 - ( ( 1.0 - x ) * ( 1.0 - x ) / ( 2.0 * a * ( 1.0 - a ) ) )
		);
		float threshold = ( x < ( 1.0 - a ) )
			? ( ( x < a ) ? cases.x : cases.y )
			: cases.z;
		return clamp( threshold , 1.0e-6, 1.0 );
	}
#endif`,pv=`#ifdef USE_ALPHAMAP
	diffuseColor.a *= texture2D( alphaMap, vAlphaMapUv ).g;
#endif`,mv=`#ifdef USE_ALPHAMAP
	uniform sampler2D alphaMap;
#endif`,gv=`#ifdef USE_ALPHATEST
	#ifdef ALPHA_TO_COVERAGE
	diffuseColor.a = smoothstep( alphaTest, alphaTest + fwidth( diffuseColor.a ), diffuseColor.a );
	if ( diffuseColor.a == 0.0 ) discard;
	#else
	if ( diffuseColor.a < alphaTest ) discard;
	#endif
#endif`,vv=`#ifdef USE_ALPHATEST
	uniform float alphaTest;
#endif`,yv=`#ifdef USE_AOMAP
	float ambientOcclusion = ( texture2D( aoMap, vAoMapUv ).r - 1.0 ) * aoMapIntensity + 1.0;
	reflectedLight.indirectDiffuse *= ambientOcclusion;
	#if defined( USE_CLEARCOAT ) 
		clearcoatSpecularIndirect *= ambientOcclusion;
	#endif
	#if defined( USE_SHEEN ) 
		sheenSpecularIndirect *= ambientOcclusion;
	#endif
	#if defined( USE_ENVMAP ) && defined( STANDARD )
		float dotNV = saturate( dot( geometryNormal, geometryViewDir ) );
		reflectedLight.indirectSpecular *= computeSpecularOcclusion( dotNV, ambientOcclusion, material.roughness );
	#endif
#endif`,xv=`#ifdef USE_AOMAP
	uniform sampler2D aoMap;
	uniform float aoMapIntensity;
#endif`,_v=`#ifdef USE_BATCHING
	#if ! defined( GL_ANGLE_multi_draw )
	#define gl_DrawID _gl_DrawID
	uniform int _gl_DrawID;
	#endif
	uniform highp sampler2D batchingTexture;
	uniform highp usampler2D batchingIdTexture;
	mat4 getBatchingMatrix( const in float i ) {
		int size = textureSize( batchingTexture, 0 ).x;
		int j = int( i ) * 4;
		int x = j % size;
		int y = j / size;
		vec4 v1 = texelFetch( batchingTexture, ivec2( x, y ), 0 );
		vec4 v2 = texelFetch( batchingTexture, ivec2( x + 1, y ), 0 );
		vec4 v3 = texelFetch( batchingTexture, ivec2( x + 2, y ), 0 );
		vec4 v4 = texelFetch( batchingTexture, ivec2( x + 3, y ), 0 );
		return mat4( v1, v2, v3, v4 );
	}
	float getIndirectIndex( const in int i ) {
		int size = textureSize( batchingIdTexture, 0 ).x;
		int x = i % size;
		int y = i / size;
		return float( texelFetch( batchingIdTexture, ivec2( x, y ), 0 ).r );
	}
#endif
#ifdef USE_BATCHING_COLOR
	uniform sampler2D batchingColorTexture;
	vec4 getBatchingColor( const in float i ) {
		int size = textureSize( batchingColorTexture, 0 ).x;
		int j = int( i );
		int x = j % size;
		int y = j / size;
		return texelFetch( batchingColorTexture, ivec2( x, y ), 0 );
	}
#endif`,bv=`#ifdef USE_BATCHING
	mat4 batchingMatrix = getBatchingMatrix( getIndirectIndex( gl_DrawID ) );
#endif`,Sv=`vec3 transformed = vec3( position );
#ifdef USE_ALPHAHASH
	vPosition = vec3( position );
#endif`,Mv=`vec3 objectNormal = vec3( normal );
#ifdef USE_TANGENT
	vec3 objectTangent = vec3( tangent.xyz );
#endif`,wv=`float G_BlinnPhong_Implicit( ) {
	return 0.25;
}
float D_BlinnPhong( const in float shininess, const in float dotNH ) {
	return RECIPROCAL_PI * ( shininess * 0.5 + 1.0 ) * pow( dotNH, shininess );
}
vec3 BRDF_BlinnPhong( const in vec3 lightDir, const in vec3 viewDir, const in vec3 normal, const in vec3 specularColor, const in float shininess ) {
	vec3 halfDir = normalize( lightDir + viewDir );
	float dotNH = saturate( dot( normal, halfDir ) );
	float dotVH = saturate( dot( viewDir, halfDir ) );
	vec3 F = F_Schlick( specularColor, 1.0, dotVH );
	float G = G_BlinnPhong_Implicit( );
	float D = D_BlinnPhong( shininess, dotNH );
	return F * ( G * D );
} // validated`,Tv=`#ifdef USE_IRIDESCENCE
	const mat3 XYZ_TO_REC709 = mat3(
		 3.2404542, -0.9692660,  0.0556434,
		-1.5371385,  1.8760108, -0.2040259,
		-0.4985314,  0.0415560,  1.0572252
	);
	vec3 Fresnel0ToIor( vec3 fresnel0 ) {
		vec3 sqrtF0 = sqrt( fresnel0 );
		return ( vec3( 1.0 ) + sqrtF0 ) / ( vec3( 1.0 ) - sqrtF0 );
	}
	vec3 IorToFresnel0( vec3 transmittedIor, float incidentIor ) {
		return pow2( ( transmittedIor - vec3( incidentIor ) ) / ( transmittedIor + vec3( incidentIor ) ) );
	}
	float IorToFresnel0( float transmittedIor, float incidentIor ) {
		return pow2( ( transmittedIor - incidentIor ) / ( transmittedIor + incidentIor ));
	}
	vec3 evalSensitivity( float OPD, vec3 shift ) {
		float phase = 2.0 * PI * OPD * 1.0e-9;
		vec3 val = vec3( 5.4856e-13, 4.4201e-13, 5.2481e-13 );
		vec3 pos = vec3( 1.6810e+06, 1.7953e+06, 2.2084e+06 );
		vec3 var = vec3( 4.3278e+09, 9.3046e+09, 6.6121e+09 );
		vec3 xyz = val * sqrt( 2.0 * PI * var ) * cos( pos * phase + shift ) * exp( - pow2( phase ) * var );
		xyz.x += 9.7470e-14 * sqrt( 2.0 * PI * 4.5282e+09 ) * cos( 2.2399e+06 * phase + shift[ 0 ] ) * exp( - 4.5282e+09 * pow2( phase ) );
		xyz /= 1.0685e-7;
		vec3 rgb = XYZ_TO_REC709 * xyz;
		return rgb;
	}
	vec3 evalIridescence( float outsideIOR, float eta2, float cosTheta1, float thinFilmThickness, vec3 baseF0 ) {
		vec3 I;
		float iridescenceIOR = mix( outsideIOR, eta2, smoothstep( 0.0, 0.03, thinFilmThickness ) );
		float sinTheta2Sq = pow2( outsideIOR / iridescenceIOR ) * ( 1.0 - pow2( cosTheta1 ) );
		float cosTheta2Sq = 1.0 - sinTheta2Sq;
		if ( cosTheta2Sq < 0.0 ) {
			return vec3( 1.0 );
		}
		float cosTheta2 = sqrt( cosTheta2Sq );
		float R0 = IorToFresnel0( iridescenceIOR, outsideIOR );
		float R12 = F_Schlick( R0, 1.0, cosTheta1 );
		float T121 = 1.0 - R12;
		float phi12 = 0.0;
		if ( iridescenceIOR < outsideIOR ) phi12 = PI;
		float phi21 = PI - phi12;
		vec3 baseIOR = Fresnel0ToIor( clamp( baseF0, 0.0, 0.9999 ) );		vec3 R1 = IorToFresnel0( baseIOR, iridescenceIOR );
		vec3 R23 = F_Schlick( R1, 1.0, cosTheta2 );
		vec3 phi23 = vec3( 0.0 );
		if ( baseIOR[ 0 ] < iridescenceIOR ) phi23[ 0 ] = PI;
		if ( baseIOR[ 1 ] < iridescenceIOR ) phi23[ 1 ] = PI;
		if ( baseIOR[ 2 ] < iridescenceIOR ) phi23[ 2 ] = PI;
		float OPD = 2.0 * iridescenceIOR * thinFilmThickness * cosTheta2;
		vec3 phi = vec3( phi21 ) + phi23;
		vec3 R123 = clamp( R12 * R23, 1e-5, 0.9999 );
		vec3 r123 = sqrt( R123 );
		vec3 Rs = pow2( T121 ) * R23 / ( vec3( 1.0 ) - R123 );
		vec3 C0 = R12 + Rs;
		I = C0;
		vec3 Cm = Rs - T121;
		for ( int m = 1; m <= 2; ++ m ) {
			Cm *= r123;
			vec3 Sm = 2.0 * evalSensitivity( float( m ) * OPD, float( m ) * phi );
			I += Cm * Sm;
		}
		return max( I, vec3( 0.0 ) );
	}
#endif`,Ev=`#ifdef USE_BUMPMAP
	uniform sampler2D bumpMap;
	uniform float bumpScale;
	vec2 dHdxy_fwd() {
		vec2 dSTdx = dFdx( vBumpMapUv );
		vec2 dSTdy = dFdy( vBumpMapUv );
		float Hll = bumpScale * texture2D( bumpMap, vBumpMapUv ).x;
		float dBx = bumpScale * texture2D( bumpMap, vBumpMapUv + dSTdx ).x - Hll;
		float dBy = bumpScale * texture2D( bumpMap, vBumpMapUv + dSTdy ).x - Hll;
		return vec2( dBx, dBy );
	}
	vec3 perturbNormalArb( vec3 surf_pos, vec3 surf_norm, vec2 dHdxy, float faceDirection ) {
		vec3 vSigmaX = normalize( dFdx( surf_pos.xyz ) );
		vec3 vSigmaY = normalize( dFdy( surf_pos.xyz ) );
		vec3 vN = surf_norm;
		vec3 R1 = cross( vSigmaY, vN );
		vec3 R2 = cross( vN, vSigmaX );
		float fDet = dot( vSigmaX, R1 ) * faceDirection;
		vec3 vGrad = sign( fDet ) * ( dHdxy.x * R1 + dHdxy.y * R2 );
		return normalize( abs( fDet ) * surf_norm - vGrad );
	}
#endif`,Av=`#if NUM_CLIPPING_PLANES > 0
	vec4 plane;
	#ifdef ALPHA_TO_COVERAGE
		float distanceToPlane, distanceGradient;
		float clipOpacity = 1.0;
		#pragma unroll_loop_start
		for ( int i = 0; i < UNION_CLIPPING_PLANES; i ++ ) {
			plane = clippingPlanes[ i ];
			distanceToPlane = - dot( vClipPosition, plane.xyz ) + plane.w;
			distanceGradient = fwidth( distanceToPlane ) / 2.0;
			clipOpacity *= smoothstep( - distanceGradient, distanceGradient, distanceToPlane );
			if ( clipOpacity == 0.0 ) discard;
		}
		#pragma unroll_loop_end
		#if UNION_CLIPPING_PLANES < NUM_CLIPPING_PLANES
			float unionClipOpacity = 1.0;
			#pragma unroll_loop_start
			for ( int i = UNION_CLIPPING_PLANES; i < NUM_CLIPPING_PLANES; i ++ ) {
				plane = clippingPlanes[ i ];
				distanceToPlane = - dot( vClipPosition, plane.xyz ) + plane.w;
				distanceGradient = fwidth( distanceToPlane ) / 2.0;
				unionClipOpacity *= 1.0 - smoothstep( - distanceGradient, distanceGradient, distanceToPlane );
			}
			#pragma unroll_loop_end
			clipOpacity *= 1.0 - unionClipOpacity;
		#endif
		diffuseColor.a *= clipOpacity;
		if ( diffuseColor.a == 0.0 ) discard;
	#else
		#pragma unroll_loop_start
		for ( int i = 0; i < UNION_CLIPPING_PLANES; i ++ ) {
			plane = clippingPlanes[ i ];
			if ( dot( vClipPosition, plane.xyz ) > plane.w ) discard;
		}
		#pragma unroll_loop_end
		#if UNION_CLIPPING_PLANES < NUM_CLIPPING_PLANES
			bool clipped = true;
			#pragma unroll_loop_start
			for ( int i = UNION_CLIPPING_PLANES; i < NUM_CLIPPING_PLANES; i ++ ) {
				plane = clippingPlanes[ i ];
				clipped = ( dot( vClipPosition, plane.xyz ) > plane.w ) && clipped;
			}
			#pragma unroll_loop_end
			if ( clipped ) discard;
		#endif
	#endif
#endif`,Rv=`#if NUM_CLIPPING_PLANES > 0
	varying vec3 vClipPosition;
	uniform vec4 clippingPlanes[ NUM_CLIPPING_PLANES ];
#endif`,Cv=`#if NUM_CLIPPING_PLANES > 0
	varying vec3 vClipPosition;
#endif`,Pv=`#if NUM_CLIPPING_PLANES > 0
	vClipPosition = - mvPosition.xyz;
#endif`,Iv=`#if defined( USE_COLOR ) || defined( USE_COLOR_ALPHA )
	diffuseColor *= vColor;
#endif`,Dv=`#if defined( USE_COLOR ) || defined( USE_COLOR_ALPHA )
	varying vec4 vColor;
#endif`,Lv=`#if defined( USE_COLOR ) || defined( USE_COLOR_ALPHA ) || defined( USE_INSTANCING_COLOR ) || defined( USE_BATCHING_COLOR )
	varying vec4 vColor;
#endif`,Uv=`#if defined( USE_COLOR ) || defined( USE_COLOR_ALPHA ) || defined( USE_INSTANCING_COLOR ) || defined( USE_BATCHING_COLOR )
	vColor = vec4( 1.0 );
#endif
#ifdef USE_COLOR_ALPHA
	vColor *= color;
#elif defined( USE_COLOR )
	vColor.rgb *= color;
#endif
#ifdef USE_INSTANCING_COLOR
	vColor.rgb *= instanceColor.rgb;
#endif
#ifdef USE_BATCHING_COLOR
	vColor *= getBatchingColor( getIndirectIndex( gl_DrawID ) );
#endif`,Nv=`#define PI 3.141592653589793
#define PI2 6.283185307179586
#define PI_HALF 1.5707963267948966
#define RECIPROCAL_PI 0.3183098861837907
#define RECIPROCAL_PI2 0.15915494309189535
#define EPSILON 1e-6
#ifndef saturate
#define saturate( a ) clamp( a, 0.0, 1.0 )
#endif
#define whiteComplement( a ) ( 1.0 - saturate( a ) )
float pow2( const in float x ) { return x*x; }
vec3 pow2( const in vec3 x ) { return x*x; }
float pow3( const in float x ) { return x*x*x; }
float pow4( const in float x ) { float x2 = x*x; return x2*x2; }
float max3( const in vec3 v ) { return max( max( v.x, v.y ), v.z ); }
float average( const in vec3 v ) { return dot( v, vec3( 0.3333333 ) ); }
highp float rand( const in vec2 uv ) {
	const highp float a = 12.9898, b = 78.233, c = 43758.5453;
	highp float dt = dot( uv.xy, vec2( a,b ) ), sn = mod( dt, PI );
	return fract( sin( sn ) * c );
}
#ifdef HIGH_PRECISION
	float precisionSafeLength( vec3 v ) { return length( v ); }
#else
	float precisionSafeLength( vec3 v ) {
		float maxComponent = max3( abs( v ) );
		return length( v / maxComponent ) * maxComponent;
	}
#endif
struct IncidentLight {
	vec3 color;
	vec3 direction;
	bool visible;
};
struct ReflectedLight {
	vec3 directDiffuse;
	vec3 directSpecular;
	vec3 indirectDiffuse;
	vec3 indirectSpecular;
};
#ifdef USE_ALPHAHASH
	varying vec3 vPosition;
#endif
vec3 transformDirection( in vec3 dir, in mat4 matrix ) {
	return normalize( ( matrix * vec4( dir, 0.0 ) ).xyz );
}
#define inverseTransformDirection transformDirectionByInverseViewMatrix
vec3 transformNormalByInverseViewMatrix( in vec3 normal, in mat4 viewMatrix ) {
	return normalize( ( vec4( normal, 0.0 ) * viewMatrix ).xyz );
}
vec3 transformDirectionByInverseViewMatrix( in vec3 dir, in mat4 viewMatrix ) {
	return normalize( ( vec4( dir, 0.0 ) * viewMatrix ).xyz );
}
bool isPerspectiveMatrix( mat4 m ) {
	return m[ 2 ][ 3 ] == - 1.0;
}
vec2 equirectUv( in vec3 dir ) {
	float u = atan( dir.z, dir.x ) * RECIPROCAL_PI2 + 0.5;
	float v = asin( clamp( dir.y, - 1.0, 1.0 ) ) * RECIPROCAL_PI + 0.5;
	return vec2( u, v );
}
vec3 BRDF_Lambert( const in vec3 diffuseColor ) {
	return RECIPROCAL_PI * diffuseColor;
}
vec3 F_Schlick( const in vec3 f0, const in float f90, const in float dotVH ) {
	float fresnel = exp2( ( - 5.55473 * dotVH - 6.98316 ) * dotVH );
	return f0 * ( 1.0 - fresnel ) + ( f90 * fresnel );
}
float F_Schlick( const in float f0, const in float f90, const in float dotVH ) {
	float fresnel = exp2( ( - 5.55473 * dotVH - 6.98316 ) * dotVH );
	return f0 * ( 1.0 - fresnel ) + ( f90 * fresnel );
} // validated`,kv=`vec3 transformedNormal = objectNormal;
#ifdef USE_TANGENT
	vec3 transformedTangent = objectTangent;
#endif
#ifdef USE_BATCHING
	mat3 bm = mat3( batchingMatrix );
	transformedNormal /= vec3( dot( bm[ 0 ], bm[ 0 ] ), dot( bm[ 1 ], bm[ 1 ] ), dot( bm[ 2 ], bm[ 2 ] ) );
	transformedNormal = bm * transformedNormal;
	#ifdef USE_TANGENT
		transformedTangent = bm * transformedTangent;
	#endif
#endif
#ifdef USE_INSTANCING
	mat3 im = mat3( instanceMatrix );
	transformedNormal /= vec3( dot( im[ 0 ], im[ 0 ] ), dot( im[ 1 ], im[ 1 ] ), dot( im[ 2 ], im[ 2 ] ) );
	transformedNormal = im * transformedNormal;
	#ifdef USE_TANGENT
		transformedTangent = im * transformedTangent;
	#endif
#endif
transformedNormal = normalMatrix * transformedNormal;
#ifdef FLIP_SIDED
	transformedNormal = - transformedNormal;
#endif
#ifdef USE_TANGENT
	transformedTangent = ( modelViewMatrix * vec4( transformedTangent, 0.0 ) ).xyz;
#endif`,Fv=`#ifdef USE_DISPLACEMENTMAP
	uniform sampler2D displacementMap;
	uniform float displacementScale;
	uniform float displacementBias;
#endif`,zv=`#ifdef USE_DISPLACEMENTMAP
	transformed += normalize( objectNormal ) * ( texture2D( displacementMap, vDisplacementMapUv ).x * displacementScale + displacementBias );
#endif`,Ov=`#ifdef USE_EMISSIVEMAP
	vec4 emissiveColor = texture2D( emissiveMap, vEmissiveMapUv );
	#ifdef DECODE_VIDEO_TEXTURE_EMISSIVE
		emissiveColor = sRGBTransferEOTF( emissiveColor );
	#endif
	totalEmissiveRadiance *= emissiveColor.rgb;
#endif`,Bv=`#ifdef USE_EMISSIVEMAP
	uniform sampler2D emissiveMap;
#endif`,Hv="gl_FragColor = linearToOutputTexel( gl_FragColor );",Vv=`vec4 LinearTransferOETF( in vec4 value ) {
	return value;
}
vec4 sRGBTransferEOTF( in vec4 value ) {
	return vec4( mix( pow( value.rgb * 0.9478672986 + vec3( 0.0521327014 ), vec3( 2.4 ) ), value.rgb * 0.0773993808, vec3( lessThanEqual( value.rgb, vec3( 0.04045 ) ) ) ), value.a );
}
vec4 sRGBTransferOETF( in vec4 value ) {
	return vec4( mix( pow( value.rgb, vec3( 0.41666 ) ) * 1.055 - vec3( 0.055 ), value.rgb * 12.92, vec3( lessThanEqual( value.rgb, vec3( 0.0031308 ) ) ) ), value.a );
}`,Gv=`#ifdef USE_ENVMAP
	#ifdef ENV_WORLDPOS
		vec3 cameraToFrag;
		if ( isOrthographic ) {
			cameraToFrag = normalize( vec3( - viewMatrix[ 0 ][ 2 ], - viewMatrix[ 1 ][ 2 ], - viewMatrix[ 2 ][ 2 ] ) );
		} else {
			cameraToFrag = normalize( vWorldPosition - cameraPosition );
		}
		vec3 worldNormal = transformNormalByInverseViewMatrix( normal, viewMatrix );
		#ifdef ENVMAP_MODE_REFLECTION
			vec3 reflectVec = reflect( cameraToFrag, worldNormal );
		#else
			vec3 reflectVec = refract( cameraToFrag, worldNormal, refractionRatio );
		#endif
	#else
		vec3 reflectVec = vReflect;
	#endif
	#ifdef ENVMAP_TYPE_CUBE
		vec4 envColor = textureCube( envMap, envMapRotation * reflectVec );
		#ifdef ENVMAP_BLENDING_MULTIPLY
			outgoingLight = mix( outgoingLight, outgoingLight * envColor.xyz, specularStrength * reflectivity );
		#elif defined( ENVMAP_BLENDING_MIX )
			outgoingLight = mix( outgoingLight, envColor.xyz, specularStrength * reflectivity );
		#elif defined( ENVMAP_BLENDING_ADD )
			outgoingLight += envColor.xyz * specularStrength * reflectivity;
		#endif
	#endif
#endif`,Wv=`#ifdef USE_ENVMAP
	uniform float envMapIntensity;
	uniform mat3 envMapRotation;
	uniform samplerCube envMap;
	#ifdef ENVMAP_TYPE_PMREM
		float roughnessToMip( const in float roughness ) {
			float r = clamp( roughness, 0.0, 1.0 );
			return ENVMAP_MAX_LOD * r * ( 2.0 - r );
		}
	#endif
#endif`,Xv=`#ifdef USE_ENVMAP
	uniform float reflectivity;
	#if defined( USE_BUMPMAP ) || defined( USE_NORMALMAP ) || defined( PHONG ) || defined( LAMBERT )
		#define ENV_WORLDPOS
	#endif
	#ifdef ENV_WORLDPOS
		varying vec3 vWorldPosition;
		uniform float refractionRatio;
	#else
		varying vec3 vReflect;
	#endif
#endif`,qv=`#ifdef USE_ENVMAP
	#if defined( USE_BUMPMAP ) || defined( USE_NORMALMAP ) || defined( PHONG ) || defined( LAMBERT )
		#define ENV_WORLDPOS
	#endif
	#ifdef ENV_WORLDPOS
		
		varying vec3 vWorldPosition;
	#else
		varying vec3 vReflect;
		uniform float refractionRatio;
	#endif
#endif`,Yv=`#ifdef USE_ENVMAP
	#ifdef ENV_WORLDPOS
		vWorldPosition = worldPosition.xyz;
	#else
		vec3 cameraToVertex;
		if ( isOrthographic ) {
			cameraToVertex = normalize( vec3( - viewMatrix[ 0 ][ 2 ], - viewMatrix[ 1 ][ 2 ], - viewMatrix[ 2 ][ 2 ] ) );
		} else {
			cameraToVertex = normalize( worldPosition.xyz - cameraPosition );
		}
		vec3 worldNormal = transformNormalByInverseViewMatrix( transformedNormal, viewMatrix );
		#ifdef ENVMAP_MODE_REFLECTION
			vReflect = reflect( cameraToVertex, worldNormal );
		#else
			vReflect = refract( cameraToVertex, worldNormal, refractionRatio );
		#endif
	#endif
#endif`,Zv=`#ifdef USE_FOG
	vFogDepth = - mvPosition.z;
#endif`,jv=`#ifdef USE_FOG
	varying float vFogDepth;
#endif`,Kv=`#ifdef USE_FOG
	#ifdef FOG_EXP2
		float fogFactor = 1.0 - exp( - fogDensity * fogDensity * vFogDepth * vFogDepth );
	#else
		float fogFactor = smoothstep( fogNear, fogFar, vFogDepth );
	#endif
	gl_FragColor.rgb = mix( gl_FragColor.rgb, fogColor, fogFactor );
#endif`,$v=`#ifdef USE_FOG
	uniform vec3 fogColor;
	varying float vFogDepth;
	#ifdef FOG_EXP2
		uniform float fogDensity;
	#else
		uniform float fogNear;
		uniform float fogFar;
	#endif
#endif`,Jv=`#ifdef USE_GRADIENTMAP
	uniform sampler2D gradientMap;
#endif
vec3 getGradientIrradiance( vec3 normal, vec3 lightDirection ) {
	float dotNL = dot( normal, lightDirection );
	vec2 coord = vec2( dotNL * 0.5 + 0.5, 0.0 );
	#ifdef USE_GRADIENTMAP
		return vec3( texture2D( gradientMap, coord ).r );
	#else
		vec2 fw = fwidth( coord ) * 0.5;
		return mix( vec3( 0.7 ), vec3( 1.0 ), smoothstep( 0.7 - fw.x, 0.7 + fw.x, coord.x ) );
	#endif
}`,Qv=`#ifdef USE_LIGHTMAP
	uniform sampler2D lightMap;
	uniform float lightMapIntensity;
#endif`,ey=`LambertMaterial material;
material.diffuseColor = diffuseColor.rgb;
material.specularStrength = specularStrength;`,ty=`varying vec3 vViewPosition;
struct LambertMaterial {
	vec3 diffuseColor;
	float specularStrength;
};
void RE_Direct_Lambert( const in IncidentLight directLight, const in vec3 geometryPosition, const in vec3 geometryNormal, const in vec3 geometryViewDir, const in vec3 geometryClearcoatNormal, const in LambertMaterial material, inout ReflectedLight reflectedLight ) {
	float dotNL = saturate( dot( geometryNormal, directLight.direction ) );
	vec3 irradiance = dotNL * directLight.color;
	reflectedLight.directDiffuse += irradiance * BRDF_Lambert( material.diffuseColor );
}
void RE_IndirectDiffuse_Lambert( const in vec3 irradiance, const in vec3 geometryPosition, const in vec3 geometryNormal, const in vec3 geometryViewDir, const in vec3 geometryClearcoatNormal, const in LambertMaterial material, inout ReflectedLight reflectedLight ) {
	reflectedLight.indirectDiffuse += irradiance * BRDF_Lambert( material.diffuseColor );
}
#define RE_Direct				RE_Direct_Lambert
#define RE_IndirectDiffuse		RE_IndirectDiffuse_Lambert`,iy=`uniform bool receiveShadow;
uniform vec3 ambientLightColor;
#if defined( USE_LIGHT_PROBES )
	uniform vec3 lightProbe[ 9 ];
#endif
vec3 shGetIrradianceAt( in vec3 normal, in vec3 shCoefficients[ 9 ] ) {
	float x = normal.x, y = normal.y, z = normal.z;
	vec3 result = shCoefficients[ 0 ] * 0.886227;
	result += shCoefficients[ 1 ] * 2.0 * 0.511664 * y;
	result += shCoefficients[ 2 ] * 2.0 * 0.511664 * z;
	result += shCoefficients[ 3 ] * 2.0 * 0.511664 * x;
	result += shCoefficients[ 4 ] * 2.0 * 0.429043 * x * y;
	result += shCoefficients[ 5 ] * 2.0 * 0.429043 * y * z;
	result += shCoefficients[ 6 ] * ( 0.743125 * z * z - 0.247708 );
	result += shCoefficients[ 7 ] * 2.0 * 0.429043 * x * z;
	result += shCoefficients[ 8 ] * 0.429043 * ( x * x - y * y );
	return result;
}
vec3 getLightProbeIrradiance( const in vec3 lightProbe[ 9 ], const in vec3 normal ) {
	vec3 worldNormal = transformNormalByInverseViewMatrix( normal, viewMatrix );
	vec3 irradiance = shGetIrradianceAt( worldNormal, lightProbe );
	return irradiance;
}
vec3 getAmbientLightIrradiance( const in vec3 ambientLightColor ) {
	vec3 irradiance = ambientLightColor;
	return irradiance;
}
float getDistanceAttenuation( const in float lightDistance, const in float cutoffDistance, const in float decayExponent ) {
	float distanceFalloff = 1.0 / max( pow( lightDistance, decayExponent ), 0.01 );
	if ( cutoffDistance > 0.0 ) {
		distanceFalloff *= pow2( saturate( 1.0 - pow4( lightDistance / cutoffDistance ) ) );
	}
	return distanceFalloff;
}
float getSpotAttenuation( const in float coneCosine, const in float penumbraCosine, const in float angleCosine ) {
	return smoothstep( coneCosine, penumbraCosine, angleCosine );
}
#if NUM_SUN_LIGHTS > 0
	struct SunLight {
		vec3 direction;
		vec3 color;
	};
	uniform SunLight sunLights[ NUM_SUN_LIGHTS ];
	void getSunLightInfo( const in SunLight sunLight, out IncidentLight light ) {
		light.color = sunLight.color;
		light.direction = sunLight.direction;
		light.visible = true;
	}
#endif
#if NUM_DIR_LIGHTS > 0
	struct DirectionalLight {
		vec3 direction;
		vec3 color;
	};
	uniform DirectionalLight directionalLights[ NUM_DIR_LIGHTS ];
	void getDirectionalLightInfo( const in DirectionalLight directionalLight, out IncidentLight light ) {
		light.color = directionalLight.color;
		light.direction = directionalLight.direction;
		light.visible = true;
	}
#endif
#if NUM_POINT_LIGHTS > 0
	struct PointLight {
		vec3 position;
		vec3 color;
		float distance;
		float decay;
	};
	uniform PointLight pointLights[ NUM_POINT_LIGHTS ];
	void getPointLightInfo( const in PointLight pointLight, const in vec3 geometryPosition, out IncidentLight light ) {
		vec3 lVector = pointLight.position - geometryPosition;
		light.direction = normalize( lVector );
		float lightDistance = length( lVector );
		light.color = pointLight.color;
		light.color *= getDistanceAttenuation( lightDistance, pointLight.distance, pointLight.decay );
		light.visible = ( light.color != vec3( 0.0 ) );
	}
#endif
#if NUM_SPOT_LIGHTS > 0
	struct SpotLight {
		vec3 position;
		vec3 direction;
		vec3 color;
		float distance;
		float decay;
		float coneCos;
		float penumbraCos;
	};
	uniform SpotLight spotLights[ NUM_SPOT_LIGHTS ];
	void getSpotLightInfo( const in SpotLight spotLight, const in vec3 geometryPosition, out IncidentLight light ) {
		vec3 lVector = spotLight.position - geometryPosition;
		light.direction = normalize( lVector );
		float angleCos = dot( light.direction, spotLight.direction );
		float spotAttenuation = getSpotAttenuation( spotLight.coneCos, spotLight.penumbraCos, angleCos );
		if ( spotAttenuation > 0.0 ) {
			float lightDistance = length( lVector );
			light.color = spotLight.color * spotAttenuation;
			light.color *= getDistanceAttenuation( lightDistance, spotLight.distance, spotLight.decay );
			light.visible = ( light.color != vec3( 0.0 ) );
		} else {
			light.color = vec3( 0.0 );
			light.visible = false;
		}
	}
#endif
#if NUM_RECT_AREA_LIGHTS > 0
	struct RectAreaLight {
		vec3 color;
		vec3 position;
		vec3 halfWidth;
		vec3 halfHeight;
	};
	uniform sampler2D ltc_1;	uniform sampler2D ltc_2;
	uniform RectAreaLight rectAreaLights[ NUM_RECT_AREA_LIGHTS ];
#endif
#if NUM_HEMI_LIGHTS > 0
	struct HemisphereLight {
		vec3 direction;
		vec3 skyColor;
		vec3 groundColor;
	};
	uniform HemisphereLight hemisphereLights[ NUM_HEMI_LIGHTS ];
	vec3 getHemisphereLightIrradiance( const in HemisphereLight hemiLight, const in vec3 normal ) {
		float dotNL = dot( normal, hemiLight.direction );
		float hemiDiffuseWeight = 0.5 * dotNL + 0.5;
		vec3 irradiance = mix( hemiLight.groundColor, hemiLight.skyColor, hemiDiffuseWeight );
		return irradiance;
	}
#endif
#include <lightprobes_pars_fragment>`,ny=`#ifdef USE_ENVMAP
	vec3 getIBLIrradiance( const in vec3 normal ) {
		#ifdef ENVMAP_TYPE_PMREM
			vec3 worldNormal = transformNormalByInverseViewMatrix( normal, viewMatrix );
			vec4 envMapColor = textureLod( envMap, envMapRotation * worldNormal, ENVMAP_MAX_LOD );
			return PI * envMapColor.rgb * envMapIntensity;
		#else
			return vec3( 0.0 );
		#endif
	}
	vec3 getIBLRadiance( const in vec3 viewDir, const in vec3 normal, const in float roughness ) {
		#ifdef ENVMAP_TYPE_PMREM
			vec3 reflectVec = reflect( - viewDir, normal );
			reflectVec = normalize( mix( reflectVec, normal, pow4( roughness ) ) );
			reflectVec = transformDirectionByInverseViewMatrix( reflectVec, viewMatrix );
			vec4 envMapColor = textureLod( envMap, envMapRotation * reflectVec, roughnessToMip( roughness ) );
			return envMapColor.rgb * envMapIntensity;
		#else
			return vec3( 0.0 );
		#endif
	}
	#ifdef USE_RETROREFLECTION
		vec3 getIBLRetroRadiance( const in vec3 viewDir, const in vec3 normal, const in float roughness ) {
			#ifdef ENVMAP_TYPE_PMREM
				vec3 retroVec = normalize( mix( viewDir, normal, pow4( roughness ) ) );
				retroVec = transformDirectionByInverseViewMatrix( retroVec, viewMatrix );
				vec4 envMapColor = textureLod( envMap, envMapRotation * retroVec, roughnessToMip( roughness ) );
				return envMapColor.rgb * envMapIntensity;
			#else
				return vec3( 0.0 );
			#endif
		}
	#endif
	#ifdef USE_ANISOTROPY
		vec3 getIBLAnisotropyRadiance( const in vec3 viewDir, const in vec3 normal, const in float roughness, const in vec3 bitangent, const in float anisotropy ) {
			#ifdef ENVMAP_TYPE_PMREM
				vec3 bentNormal = cross( bitangent, viewDir );
				bentNormal = normalize( cross( bentNormal, bitangent ) );
				bentNormal = normalize( mix( bentNormal, normal, pow2( pow2( 1.0 - anisotropy * ( 1.0 - roughness ) ) ) ) );
				return getIBLRadiance( viewDir, bentNormal, roughness );
			#else
				return vec3( 0.0 );
			#endif
		}
		#ifdef USE_RETROREFLECTION
			vec3 getIBLAnisotropyRetroRadiance( const in vec3 viewDir, const in vec3 normal, const in float roughness, const in vec3 bitangent, const in float anisotropy ) {
				#ifdef ENVMAP_TYPE_PMREM
					vec3 bentNormal = cross( bitangent, viewDir );
					bentNormal = normalize( cross( bentNormal, bitangent ) );
					bentNormal = normalize( mix( bentNormal, normal, pow2( pow2( 1.0 - anisotropy * ( 1.0 - roughness ) ) ) ) );
					return getIBLRetroRadiance( viewDir, bentNormal, roughness );
				#else
					return vec3( 0.0 );
				#endif
			}
		#endif
	#endif
#endif`,sy=`ToonMaterial material;
material.diffuseColor = diffuseColor.rgb;`,ry=`varying vec3 vViewPosition;
struct ToonMaterial {
	vec3 diffuseColor;
};
void RE_Direct_Toon( const in IncidentLight directLight, const in vec3 geometryPosition, const in vec3 geometryNormal, const in vec3 geometryViewDir, const in vec3 geometryClearcoatNormal, const in ToonMaterial material, inout ReflectedLight reflectedLight ) {
	vec3 irradiance = getGradientIrradiance( geometryNormal, directLight.direction ) * directLight.color;
	reflectedLight.directDiffuse += irradiance * BRDF_Lambert( material.diffuseColor );
}
void RE_IndirectDiffuse_Toon( const in vec3 irradiance, const in vec3 geometryPosition, const in vec3 geometryNormal, const in vec3 geometryViewDir, const in vec3 geometryClearcoatNormal, const in ToonMaterial material, inout ReflectedLight reflectedLight ) {
	reflectedLight.indirectDiffuse += irradiance * BRDF_Lambert( material.diffuseColor );
}
#define RE_Direct				RE_Direct_Toon
#define RE_IndirectDiffuse		RE_IndirectDiffuse_Toon`,oy=`BlinnPhongMaterial material;
material.diffuseColor = diffuseColor.rgb;
material.specularColor = specular;
material.specularShininess = shininess;
material.specularStrength = specularStrength;`,ay=`varying vec3 vViewPosition;
struct BlinnPhongMaterial {
	vec3 diffuseColor;
	vec3 specularColor;
	float specularShininess;
	float specularStrength;
};
void RE_Direct_BlinnPhong( const in IncidentLight directLight, const in vec3 geometryPosition, const in vec3 geometryNormal, const in vec3 geometryViewDir, const in vec3 geometryClearcoatNormal, const in BlinnPhongMaterial material, inout ReflectedLight reflectedLight ) {
	float dotNL = saturate( dot( geometryNormal, directLight.direction ) );
	vec3 irradiance = dotNL * directLight.color;
	reflectedLight.directDiffuse += irradiance * BRDF_Lambert( material.diffuseColor );
	reflectedLight.directSpecular += irradiance * BRDF_BlinnPhong( directLight.direction, geometryViewDir, geometryNormal, material.specularColor, material.specularShininess ) * material.specularStrength;
}
void RE_IndirectDiffuse_BlinnPhong( const in vec3 irradiance, const in vec3 geometryPosition, const in vec3 geometryNormal, const in vec3 geometryViewDir, const in vec3 geometryClearcoatNormal, const in BlinnPhongMaterial material, inout ReflectedLight reflectedLight ) {
	reflectedLight.indirectDiffuse += irradiance * BRDF_Lambert( material.diffuseColor );
}
#define RE_Direct				RE_Direct_BlinnPhong
#define RE_IndirectDiffuse		RE_IndirectDiffuse_BlinnPhong`,ly=`PhysicalMaterial material;
material.diffuseColor = diffuseColor.rgb;
material.diffuseContribution = diffuseColor.rgb * ( 1.0 - metalnessFactor );
material.metalness = metalnessFactor;
vec3 dxy = max( abs( dFdx( nonPerturbedNormal ) ), abs( dFdy( nonPerturbedNormal ) ) );
float geometryRoughness = max( max( dxy.x, dxy.y ), dxy.z );
material.roughness = max( roughnessFactor, 0.045 );
material.roughness += geometryRoughness;
material.roughness = min( material.roughness, 1.0 );
#ifdef USE_DIFFUSE_ROUGHNESS
	float diffuseRoughnessFactor = diffuseRoughness;
	#ifdef USE_DIFFUSE_ROUGHNESSMAP
		diffuseRoughnessFactor *= texture2D( diffuseRoughnessMap, vDiffuseRoughnessMapUv ).r;
	#endif
	material.diffuseRoughness = saturate( diffuseRoughnessFactor );
#endif
#ifdef IOR
	material.ior = ior;
	#ifdef USE_SPECULAR
		float specularIntensityFactor = specularIntensity;
		vec3 specularColorFactor = specularColor;
		#ifdef USE_SPECULAR_COLORMAP
			specularColorFactor *= texture2D( specularColorMap, vSpecularColorMapUv ).rgb;
		#endif
		#ifdef USE_SPECULAR_INTENSITYMAP
			specularIntensityFactor *= texture2D( specularIntensityMap, vSpecularIntensityMapUv ).a;
		#endif
		material.specularF90 = mix( specularIntensityFactor, 1.0, metalnessFactor );
	#else
		float specularIntensityFactor = 1.0;
		vec3 specularColorFactor = vec3( 1.0 );
		material.specularF90 = 1.0;
	#endif
	material.specularColor = min( pow2( ( material.ior - 1.0 ) / ( material.ior + 1.0 ) ) * specularColorFactor, vec3( 1.0 ) ) * specularIntensityFactor;
	material.specularColorBlended = mix( material.specularColor, diffuseColor.rgb, metalnessFactor );
#else
	material.specularColor = vec3( 0.04 );
	material.specularColorBlended = mix( material.specularColor, diffuseColor.rgb, metalnessFactor );
	material.specularF90 = 1.0;
#endif
#ifdef USE_CLEARCOAT
	material.clearcoat = clearcoat;
	material.clearcoatRoughness = clearcoatRoughness;
	material.clearcoatF0 = vec3( 0.04 );
	material.clearcoatF90 = 1.0;
	#ifdef USE_CLEARCOATMAP
		material.clearcoat *= texture2D( clearcoatMap, vClearcoatMapUv ).x;
	#endif
	#ifdef USE_CLEARCOAT_ROUGHNESSMAP
		material.clearcoatRoughness *= texture2D( clearcoatRoughnessMap, vClearcoatRoughnessMapUv ).y;
	#endif
	material.clearcoat = saturate( material.clearcoat );	material.clearcoatRoughness = max( material.clearcoatRoughness, 0.045 );
	material.clearcoatRoughness += geometryRoughness;
	material.clearcoatRoughness = min( material.clearcoatRoughness, 1.0 );
#endif
#ifdef USE_DISPERSION
	material.dispersion = dispersion;
#endif
#ifdef USE_RETROREFLECTION
	material.retroreflectivity = retroreflectivity;
#endif
#ifdef USE_IRIDESCENCE
	material.iridescence = iridescence;
	material.iridescenceIOR = iridescenceIOR;
	#ifdef USE_IRIDESCENCEMAP
		material.iridescence *= texture2D( iridescenceMap, vIridescenceMapUv ).r;
	#endif
	#ifdef USE_IRIDESCENCE_THICKNESSMAP
		material.iridescenceThickness = (iridescenceThicknessMaximum - iridescenceThicknessMinimum) * texture2D( iridescenceThicknessMap, vIridescenceThicknessMapUv ).g + iridescenceThicknessMinimum;
	#else
		material.iridescenceThickness = iridescenceThicknessMaximum;
	#endif
#endif
#ifdef USE_SHEEN
	material.sheenColor = sheenColor;
	#ifdef USE_SHEEN_COLORMAP
		material.sheenColor *= texture2D( sheenColorMap, vSheenColorMapUv ).rgb;
	#endif
	material.sheenRoughness = clamp( sheenRoughness, 0.0001, 1.0 );
	#ifdef USE_SHEEN_ROUGHNESSMAP
		material.sheenRoughness *= texture2D( sheenRoughnessMap, vSheenRoughnessMapUv ).a;
	#endif
#endif
#ifdef USE_ANISOTROPY
	#ifdef USE_ANISOTROPYMAP
		mat2 anisotropyMat = mat2( anisotropyVector.x, anisotropyVector.y, - anisotropyVector.y, anisotropyVector.x );
		vec3 anisotropyPolar = texture2D( anisotropyMap, vAnisotropyMapUv ).rgb;
		vec2 anisotropyV = anisotropyMat * normalize( 2.0 * anisotropyPolar.rg - vec2( 1.0 ) ) * anisotropyPolar.b;
	#else
		vec2 anisotropyV = anisotropyVector;
	#endif
	material.anisotropy = length( anisotropyV );
	if( material.anisotropy == 0.0 ) {
		anisotropyV = vec2( 1.0, 0.0 );
	} else {
		anisotropyV /= material.anisotropy;
		material.anisotropy = saturate( material.anisotropy );
	}
	material.alphaT = mix( pow2( material.roughness ), 1.0, pow2( material.anisotropy ) );
	material.anisotropyT = tbn[ 0 ] * anisotropyV.x + tbn[ 1 ] * anisotropyV.y;
	material.anisotropyB = tbn[ 1 ] * anisotropyV.x - tbn[ 0 ] * anisotropyV.y;
#endif`,cy=`uniform sampler2D dfgLUT;
struct PhysicalMaterial {
	vec3 diffuseColor;
	vec3 diffuseContribution;
	vec3 specularColor;
	vec3 specularColorBlended;
	float roughness;
	float metalness;
	float specularF90;
	float dispersion;
	vec2 dfg;
	vec3 multiScatteringCompensation;
	#ifdef USE_DIFFUSE_ROUGHNESS
		float diffuseRoughness;
	#endif
	#ifdef USE_RETROREFLECTION
		float retroreflectivity;
	#endif
	#ifdef USE_CLEARCOAT
		float clearcoat;
		float clearcoatRoughness;
		vec3 clearcoatF0;
		float clearcoatF90;
	#endif
	#ifdef USE_IRIDESCENCE
		float iridescence;
		float iridescenceIOR;
		float iridescenceThickness;
		vec3 iridescenceFresnel;
		vec3 iridescenceF0Dielectric;
		vec3 iridescenceF0Metallic;
	#endif
	#ifdef USE_SHEEN
		vec3 sheenColor;
		float sheenRoughness;
	#endif
	#ifdef IOR
		float ior;
	#endif
	#ifdef USE_TRANSMISSION
		float transmission;
		float transmissionAlpha;
		float thickness;
		float attenuationDistance;
		vec3 attenuationColor;
	#endif
	#ifdef USE_ANISOTROPY
		float anisotropy;
		float alphaT;
		vec3 anisotropyT;
		vec3 anisotropyB;
	#endif
};
vec3 clearcoatSpecularDirect = vec3( 0.0 );
vec3 clearcoatSpecularIndirect = vec3( 0.0 );
vec3 sheenSpecularDirect = vec3( 0.0 );
vec3 sheenSpecularIndirect = vec3(0.0 );
vec3 Schlick_to_F0( const in vec3 f, const in float f90, const in float dotVH ) {
    float x = clamp( 1.0 - dotVH, 0.0, 1.0 );
    float x2 = x * x;
    float x5 = clamp( x * x2 * x2, 0.0, 0.9999 );
    return ( f - vec3( f90 ) * x5 ) / ( 1.0 - x5 );
}
#ifdef USE_DIFFUSE_ROUGHNESS
	const float EON_EPSILON = 1e-7;
	float FON_DirectionalAlbedo( const in float mu, const in float roughness, const in float A ) {
		float muComp = 1.0 - mu;
		float gOverPi = muComp * ( 0.0571085289 + muComp * ( 0.491881867 + muComp * ( - 0.332181442 + muComp * 0.0714429953 ) ) );
		return A * ( 1.0 + roughness * gOverPi );
	}
	vec3 BRDF_EON( const in vec3 lightDir, const in vec3 viewDir, const in vec3 normal, const in vec3 diffuseColor, const in float roughness ) {
		vec3 rho = saturate( diffuseColor );
		if ( roughness <= EON_EPSILON ) return BRDF_Lambert( rho );
		float dotNL = saturate( dot( normal, lightDir ) );
		float dotNV = saturate( dot( normal, viewDir ) );
		float s = dot( lightDir, viewDir ) - dotNL * dotNV;
		float sOverT = ( s > 0.0 ) ? s / max( max( dotNL, dotNV ), EON_EPSILON ) : s;
		float A = 1.0 / ( 1.0 + ( 0.5 - 2.0 / ( 3.0 * PI ) ) * roughness );
		vec3 singleScatter = rho * RECIPROCAL_PI * A * ( 1.0 + roughness * sOverT );
		float averageAlbedo = A * ( 1.0 + ( 2.0 / 3.0 - 28.0 / ( 15.0 * PI ) ) * roughness );
		float albedoV = FON_DirectionalAlbedo( dotNV, roughness, A );
		float albedoL = FON_DirectionalAlbedo( dotNL, roughness, A );
		vec3 rhoMultiScatter = rho * rho * averageAlbedo / max( vec3( EON_EPSILON ), vec3( 1.0 ) - rho * ( 1.0 - averageAlbedo ) );
		vec3 multiScatter = rhoMultiScatter * RECIPROCAL_PI
			* max( EON_EPSILON, 1.0 - albedoV )
			* max( EON_EPSILON, 1.0 - albedoL )
			/ max( EON_EPSILON, 1.0 - averageAlbedo );
		return singleScatter + multiScatter;
	}
	vec3 EON_DirectionalAlbedo( const in vec3 diffuseColor, const in float roughness, const in float dotNV ) {
		vec3 rho = saturate( diffuseColor );
		if ( roughness <= EON_EPSILON ) return rho;
		float A = 1.0 / ( 1.0 + ( 0.5 - 2.0 / ( 3.0 * PI ) ) * roughness );
		float directionalAlbedo = FON_DirectionalAlbedo( dotNV, roughness, A );
		float averageAlbedo = A * ( 1.0 + ( 2.0 / 3.0 - 28.0 / ( 15.0 * PI ) ) * roughness );
		vec3 rhoMultiScatter = rho * rho * averageAlbedo / max( vec3( EON_EPSILON ), vec3( 1.0 ) - rho * ( 1.0 - averageAlbedo ) );
		return rho * directionalAlbedo + rhoMultiScatter * ( 1.0 - directionalAlbedo );
	}
#endif
float V_GGX_SmithCorrelated( const in float alpha, const in float dotNL, const in float dotNV ) {
	float a2 = pow2( alpha );
	float gv = dotNL * sqrt( a2 + ( 1.0 - a2 ) * pow2( dotNV ) );
	float gl = dotNV * sqrt( a2 + ( 1.0 - a2 ) * pow2( dotNL ) );
	return 0.5 / max( gv + gl, EPSILON );
}
float D_GGX( const in float alpha, const in float dotNH ) {
	float a2 = pow2( alpha );
	float denom = pow2( dotNH ) * ( a2 - 1.0 ) + 1.0;
	return RECIPROCAL_PI * a2 / pow2( denom );
}
#ifdef USE_ANISOTROPY
	float V_GGX_SmithCorrelated_Anisotropic( const in float alphaT, const in float alphaB, const in float dotTV, const in float dotBV, const in float dotTL, const in float dotBL, const in float dotNV, const in float dotNL ) {
		float gv = dotNL * length( vec3( alphaT * dotTV, alphaB * dotBV, dotNV ) );
		float gl = dotNV * length( vec3( alphaT * dotTL, alphaB * dotBL, dotNL ) );
		return 0.5 / max( gv + gl, EPSILON );
	}
	float D_GGX_Anisotropic( const in float alphaT, const in float alphaB, const in float dotNH, const in float dotTH, const in float dotBH ) {
		float a2 = alphaT * alphaB;
		highp vec3 v = vec3( alphaB * dotTH, alphaT * dotBH, a2 * dotNH );
		highp float v2 = dot( v, v );
		float w2 = a2 / v2;
		return RECIPROCAL_PI * a2 * pow2 ( w2 );
	}
#endif
#ifdef USE_CLEARCOAT
	vec3 BRDF_GGX_Clearcoat( const in vec3 lightDir, const in vec3 viewDir, const in vec3 normal, const in PhysicalMaterial material) {
		vec3 f0 = material.clearcoatF0;
		float f90 = material.clearcoatF90;
		float roughness = max( material.clearcoatRoughness, 0.045 );
		float alpha = pow2( roughness );
		vec3 halfDir = normalize( lightDir + viewDir );
		float dotNL = saturate( dot( normal, lightDir ) );
		float dotNV = saturate( dot( normal, viewDir ) );
		float dotNH = saturate( dot( normal, halfDir ) );
		float dotVH = saturate( dot( viewDir, halfDir ) );
		vec3 F = F_Schlick( f0, f90, dotVH );
		float V = V_GGX_SmithCorrelated( alpha, dotNL, dotNV );
		float D = D_GGX( alpha, dotNH );
		return F * ( V * D );
	}
#endif
vec3 BRDF_GGX( const in vec3 lightDir, const in vec3 viewDir, const in vec3 normal, const in PhysicalMaterial material ) {
	vec3 f0 = material.specularColorBlended;
	float f90 = material.specularF90;
	float roughness = max( material.roughness, 0.045 );
	float alpha = pow2( roughness );
	vec3 halfDir = normalize( lightDir + viewDir );
	float dotNL = saturate( dot( normal, lightDir ) );
	float dotNV = saturate( dot( normal, viewDir ) );
	float dotNH = saturate( dot( normal, halfDir ) );
	float dotVH = saturate( dot( viewDir, halfDir ) );
	vec3 F = F_Schlick( f0, f90, dotVH );
	#ifdef USE_IRIDESCENCE
		F = mix( F, material.iridescenceFresnel, material.iridescence );
	#endif
	#ifdef USE_ANISOTROPY
		float dotTL = dot( material.anisotropyT, lightDir );
		float dotTV = dot( material.anisotropyT, viewDir );
		float dotTH = dot( material.anisotropyT, halfDir );
		float dotBL = dot( material.anisotropyB, lightDir );
		float dotBV = dot( material.anisotropyB, viewDir );
		float dotBH = dot( material.anisotropyB, halfDir );
		float alphaT = max( material.alphaT, alpha );
		float V = V_GGX_SmithCorrelated_Anisotropic( alphaT, alpha, dotTV, dotBV, dotTL, dotBL, dotNV, dotNL );
		float D = D_GGX_Anisotropic( alphaT, alpha, dotNH, dotTH, dotBH );
	#else
		float V = V_GGX_SmithCorrelated( alpha, dotNL, dotNV );
		float D = D_GGX( alpha, dotNH );
	#endif
	return F * ( V * D );
}
vec2 LTC_Uv( const in vec3 N, const in vec3 V, const in float roughness ) {
	const float LUT_SIZE = 64.0;
	const float LUT_SCALE = ( LUT_SIZE - 1.0 ) / LUT_SIZE;
	const float LUT_BIAS = 0.5 / LUT_SIZE;
	float dotNV = saturate( dot( N, V ) );
	vec2 uv = vec2( roughness, sqrt( 1.0 - dotNV ) );
	uv = uv * LUT_SCALE + LUT_BIAS;
	return uv;
}
float LTC_ClippedSphereFormFactor( const in vec3 f ) {
	float l = length( f );
	return max( ( l * l + f.z ) / ( l + 1.0 ), 0.0 );
}
vec3 LTC_EdgeVectorFormFactor( const in vec3 v1, const in vec3 v2 ) {
	float x = dot( v1, v2 );
	float y = abs( x );
	float a = 0.8543985 + ( 0.4965155 + 0.0145206 * y ) * y;
	float b = 3.4175940 + ( 4.1616724 + y ) * y;
	float v = a / b;
	float theta_sintheta = ( x > 0.0 ) ? v : 0.5 * inversesqrt( max( 1.0 - x * x, 1e-7 ) ) - v;
	return cross( v1, v2 ) * theta_sintheta;
}
vec3 LTC_Evaluate( const in vec3 N, const in vec3 V, const in vec3 P, const in mat3 mInv, const in vec3 rectCoords[ 4 ] ) {
	vec3 v1 = rectCoords[ 1 ] - rectCoords[ 0 ];
	vec3 v2 = rectCoords[ 3 ] - rectCoords[ 0 ];
	vec3 lightNormal = cross( v1, v2 );
	if( dot( lightNormal, P - rectCoords[ 0 ] ) < 0.0 ) return vec3( 0.0 );
	vec3 T1, T2;
	T1 = normalize( V - N * dot( V, N ) );
	T2 = - cross( N, T1 );
	mat3 mat = mInv * transpose( mat3( T1, T2, N ) );
	vec3 coords[ 4 ];
	coords[ 0 ] = mat * ( rectCoords[ 0 ] - P );
	coords[ 1 ] = mat * ( rectCoords[ 1 ] - P );
	coords[ 2 ] = mat * ( rectCoords[ 2 ] - P );
	coords[ 3 ] = mat * ( rectCoords[ 3 ] - P );
	coords[ 0 ] = normalize( coords[ 0 ] );
	coords[ 1 ] = normalize( coords[ 1 ] );
	coords[ 2 ] = normalize( coords[ 2 ] );
	coords[ 3 ] = normalize( coords[ 3 ] );
	vec3 vectorFormFactor = vec3( 0.0 );
	vectorFormFactor += LTC_EdgeVectorFormFactor( coords[ 0 ], coords[ 1 ] );
	vectorFormFactor += LTC_EdgeVectorFormFactor( coords[ 1 ], coords[ 2 ] );
	vectorFormFactor += LTC_EdgeVectorFormFactor( coords[ 2 ], coords[ 3 ] );
	vectorFormFactor += LTC_EdgeVectorFormFactor( coords[ 3 ], coords[ 0 ] );
	float result = LTC_ClippedSphereFormFactor( vectorFormFactor );
	return vec3( result );
}
#if defined( USE_SHEEN )
float D_Charlie( float roughness, float dotNH ) {
	float alpha = pow2( roughness );
	float invAlpha = 1.0 / alpha;
	float cos2h = dotNH * dotNH;
	float sin2h = max( 1.0 - cos2h, 0.0078125 );
	return ( 2.0 + invAlpha ) * pow( sin2h, invAlpha * 0.5 ) / ( 2.0 * PI );
}
float V_Neubelt( float dotNV, float dotNL ) {
	return saturate( 1.0 / ( 4.0 * ( dotNL + dotNV - dotNL * dotNV ) ) );
}
vec3 BRDF_Sheen( const in vec3 lightDir, const in vec3 viewDir, const in vec3 normal, vec3 sheenColor, const in float sheenRoughness ) {
	vec3 halfDir = normalize( lightDir + viewDir );
	float dotNL = saturate( dot( normal, lightDir ) );
	float dotNV = saturate( dot( normal, viewDir ) );
	float dotNH = saturate( dot( normal, halfDir ) );
	float D = D_Charlie( sheenRoughness, dotNH );
	float V = V_Neubelt( dotNV, dotNL );
	return sheenColor * ( D * V );
}
#endif
float IBLSheenBRDF( const in vec3 normal, const in vec3 viewDir, const in float roughness ) {
	float dotNV = saturate( dot( normal, viewDir ) );
	float r2 = roughness * roughness;
	float rInv = 1.0 / ( roughness + 0.1 );
	float a = -1.9362 + 1.0678 * roughness + 0.4573 * r2 - 0.8469 * rInv;
	float b = -0.6014 + 0.5538 * roughness - 0.4670 * r2 - 0.1255 * rInv;
	float DG = exp( a * dotNV + b );
	return saturate( DG );
}
vec3 EnvironmentBRDF( const in vec3 normal, const in vec3 viewDir, const in vec3 specularColor, const in float specularF90, const in float roughness ) {
	float dotNV = saturate( dot( normal, viewDir ) );
	vec2 fab = texture2D( dfgLUT, vec2( roughness, dotNV ) ).rg;
	return specularColor * fab.x + specularF90 * fab.y;
}
#ifdef USE_IRIDESCENCE
void computeMultiscatteringIridescence( const in vec2 fab, const in vec3 specularColor, const in float specularF90, const in float iridescence, const in vec3 iridescenceF0, inout vec3 singleScatter, inout vec3 multiScatter ) {
#else
void computeMultiscattering( const in vec2 fab, const in vec3 specularColor, const in float specularF90, inout vec3 singleScatter, inout vec3 multiScatter ) {
#endif
	#ifdef USE_IRIDESCENCE
		vec3 Fr = mix( specularColor, iridescenceF0, iridescence );
	#else
		vec3 Fr = specularColor;
	#endif
	vec3 FssEss = Fr * fab.x + specularF90 * fab.y;
	float Ess = fab.x + fab.y;
	float Ems = 1.0 - Ess;
	vec3 Favg = Fr + ( 1.0 - Fr ) * 0.047619;	vec3 Fms = FssEss * Favg / ( 1.0 - Ems * Favg );
	singleScatter += FssEss;
	multiScatter += Fms * Ems;
}
#if NUM_RECT_AREA_LIGHTS > 0
	void RE_Direct_RectArea_Physical( const in RectAreaLight rectAreaLight, const in vec3 geometryPosition, const in vec3 geometryNormal, const in vec3 geometryViewDir, const in vec3 geometryClearcoatNormal, const in PhysicalMaterial material, inout ReflectedLight reflectedLight ) {
		vec3 normal = geometryNormal;
		vec3 viewDir = geometryViewDir;
		vec3 position = geometryPosition;
		vec3 lightPos = rectAreaLight.position;
		vec3 halfWidth = rectAreaLight.halfWidth;
		vec3 halfHeight = rectAreaLight.halfHeight;
		vec3 lightColor = rectAreaLight.color;
		float roughness = material.roughness;
		vec3 rectCoords[ 4 ];
		rectCoords[ 0 ] = lightPos + halfWidth - halfHeight;		rectCoords[ 1 ] = lightPos - halfWidth - halfHeight;
		rectCoords[ 2 ] = lightPos - halfWidth + halfHeight;
		rectCoords[ 3 ] = lightPos + halfWidth + halfHeight;
		vec2 uv = LTC_Uv( normal, viewDir, roughness );
		vec4 t1 = texture2D( ltc_1, uv );
		vec4 t2 = texture2D( ltc_2, uv );
		mat3 mInv = mat3(
			vec3( t1.x, 0, t1.y ),
			vec3(    0, 1,    0 ),
			vec3( t1.z, 0, t1.w )
		);
		vec3 fresnel = ( material.specularColorBlended * t2.x + ( material.specularF90 - material.specularColorBlended ) * t2.y );
		reflectedLight.directSpecular += lightColor * fresnel * LTC_Evaluate( normal, viewDir, position, mInv, rectCoords );
		reflectedLight.directDiffuse += lightColor * material.diffuseContribution * LTC_Evaluate( normal, viewDir, position, mat3( 1.0 ), rectCoords );
		#ifdef USE_CLEARCOAT
			vec3 Ncc = geometryClearcoatNormal;
			vec2 uvClearcoat = LTC_Uv( Ncc, viewDir, material.clearcoatRoughness );
			vec4 t1Clearcoat = texture2D( ltc_1, uvClearcoat );
			vec4 t2Clearcoat = texture2D( ltc_2, uvClearcoat );
			mat3 mInvClearcoat = mat3(
				vec3( t1Clearcoat.x, 0, t1Clearcoat.y ),
				vec3(             0, 1,             0 ),
				vec3( t1Clearcoat.z, 0, t1Clearcoat.w )
			);
			vec3 fresnelClearcoat = material.clearcoatF0 * t2Clearcoat.x + ( material.clearcoatF90 - material.clearcoatF0 ) * t2Clearcoat.y;
			clearcoatSpecularDirect += lightColor * fresnelClearcoat * LTC_Evaluate( Ncc, viewDir, position, mInvClearcoat, rectCoords );
		#endif
	}
#endif
void RE_Direct_Physical( const in IncidentLight directLight, const in vec3 geometryPosition, const in vec3 geometryNormal, const in vec3 geometryViewDir, const in vec3 geometryClearcoatNormal, const in PhysicalMaterial material, inout ReflectedLight reflectedLight ) {
	float dotNL = saturate( dot( geometryNormal, directLight.direction ) );
	vec3 irradiance = dotNL * directLight.color;
	#ifdef USE_CLEARCOAT
		float dotNLcc = saturate( dot( geometryClearcoatNormal, directLight.direction ) );
		vec3 ccIrradiance = dotNLcc * directLight.color;
		clearcoatSpecularDirect += ccIrradiance * BRDF_GGX_Clearcoat( directLight.direction, geometryViewDir, geometryClearcoatNormal, material );
	#endif
	#ifdef USE_SHEEN
 
 		sheenSpecularDirect += irradiance * BRDF_Sheen( directLight.direction, geometryViewDir, geometryNormal, material.sheenColor, material.sheenRoughness );
 
 		float sheenAlbedoV = IBLSheenBRDF( geometryNormal, geometryViewDir, material.sheenRoughness );
 		float sheenAlbedoL = IBLSheenBRDF( geometryNormal, directLight.direction, material.sheenRoughness );
 
 		float sheenEnergyComp = 1.0 - max3( material.sheenColor ) * max( sheenAlbedoV, sheenAlbedoL );
 
 		irradiance *= sheenEnergyComp;
 
 	#endif
	vec3 specularBRDF = BRDF_GGX( directLight.direction, geometryViewDir, geometryNormal, material );
	#ifdef USE_RETROREFLECTION
		vec3 retroViewDir = reflect( - geometryViewDir, geometryNormal );
		vec3 retroSpecularBRDF = BRDF_GGX( directLight.direction, retroViewDir, geometryNormal, material );
		specularBRDF = mix( specularBRDF, retroSpecularBRDF, saturate( material.retroreflectivity ) );
	#endif
	reflectedLight.directSpecular += irradiance * specularBRDF * material.multiScatteringCompensation;
	vec3 halfDir = normalize( directLight.direction + geometryViewDir );
	float dotVH = saturate( dot( geometryViewDir, halfDir ) );
	vec3 F = F_Schlick( material.specularColor, material.specularF90, dotVH );
	#ifdef USE_RETROREFLECTION
		vec3 retroHalfDir = normalize( directLight.direction + retroViewDir );
		float dotRetroVH = saturate( dot( retroViewDir, retroHalfDir ) );
		vec3 retroF = F_Schlick( material.specularColor, material.specularF90, dotRetroVH );
		F = mix( F, retroF, saturate( material.retroreflectivity ) );
	#endif
	#ifdef USE_DIFFUSE_ROUGHNESS
		vec3 diffuseBRDF = BRDF_EON( directLight.direction, geometryViewDir, geometryNormal, material.diffuseColor, material.diffuseRoughness ) * ( 1.0 - material.metalness );
	#else
		vec3 diffuseBRDF = BRDF_Lambert( material.diffuseContribution );
	#endif
	reflectedLight.directDiffuse += irradiance * diffuseBRDF * ( 1.0 - F );
}
void RE_IndirectDiffuse_Physical( const in vec3 irradiance, const in vec3 geometryPosition, const in vec3 geometryNormal, const in vec3 geometryViewDir, const in vec3 geometryClearcoatNormal, const in PhysicalMaterial material, inout ReflectedLight reflectedLight ) {
	vec3 singleScattering = vec3( 0.0 );
	vec3 multiScattering = vec3( 0.0 );
	#ifdef USE_IRIDESCENCE
		computeMultiscatteringIridescence( material.dfg, material.specularColor, material.specularF90, material.iridescence, material.iridescenceF0Dielectric, singleScattering, multiScattering );
	#else
		computeMultiscattering( material.dfg, material.specularColor, material.specularF90, singleScattering, multiScattering );
	#endif
	#ifdef USE_DIFFUSE_ROUGHNESS
		float dotNV = saturate( dot( geometryNormal, geometryViewDir ) );
		vec3 diffuseAlbedo = EON_DirectionalAlbedo( material.diffuseColor, material.diffuseRoughness, dotNV ) * ( 1.0 - material.metalness );
		vec3 diffuse = irradiance * RECIPROCAL_PI * diffuseAlbedo * ( 1.0 - singleScattering - multiScattering );
	#else
		vec3 diffuse = irradiance * BRDF_Lambert( material.diffuseContribution ) * ( 1.0 - singleScattering - multiScattering );
	#endif
	#ifdef USE_SHEEN
		float sheenAlbedo = IBLSheenBRDF( geometryNormal, geometryViewDir, material.sheenRoughness );
		sheenSpecularIndirect += irradiance * material.sheenColor * sheenAlbedo * RECIPROCAL_PI;
		float sheenEnergyComp = 1.0 - max3( material.sheenColor ) * sheenAlbedo;
		diffuse *= sheenEnergyComp;
	#endif
	reflectedLight.indirectDiffuse += diffuse;
}
void RE_IndirectSpecular_Physical( const in vec3 radiance, const in vec3 irradiance, const in vec3 clearcoatRadiance, const in vec3 geometryPosition, const in vec3 geometryNormal, const in vec3 geometryViewDir, const in vec3 geometryClearcoatNormal, const in PhysicalMaterial material, inout ReflectedLight reflectedLight) {
	#ifdef USE_CLEARCOAT
		clearcoatSpecularIndirect += clearcoatRadiance * EnvironmentBRDF( geometryClearcoatNormal, geometryViewDir, material.clearcoatF0, material.clearcoatF90, material.clearcoatRoughness );
	#endif
	#ifdef USE_SHEEN
		sheenSpecularIndirect += irradiance * material.sheenColor * IBLSheenBRDF( geometryNormal, geometryViewDir, material.sheenRoughness ) * RECIPROCAL_PI;
 	#endif
	vec3 singleScatteringDielectric = vec3( 0.0 );
	vec3 multiScatteringDielectric = vec3( 0.0 );
	vec3 singleScatteringMetallic = vec3( 0.0 );
	vec3 multiScatteringMetallic = vec3( 0.0 );
	#ifdef USE_IRIDESCENCE
		computeMultiscatteringIridescence( material.dfg, material.specularColor, material.specularF90, material.iridescence, material.iridescenceF0Dielectric, singleScatteringDielectric, multiScatteringDielectric );
		computeMultiscatteringIridescence( material.dfg, material.diffuseColor, material.specularF90, material.iridescence, material.iridescenceF0Metallic, singleScatteringMetallic, multiScatteringMetallic );
	#else
		computeMultiscattering( material.dfg, material.specularColor, material.specularF90, singleScatteringDielectric, multiScatteringDielectric );
		computeMultiscattering( material.dfg, material.diffuseColor, material.specularF90, singleScatteringMetallic, multiScatteringMetallic );
	#endif
	vec3 singleScattering = mix( singleScatteringDielectric, singleScatteringMetallic, material.metalness );
	vec3 multiScattering = mix( multiScatteringDielectric, multiScatteringMetallic, material.metalness );
	vec3 totalScatteringDielectric = singleScatteringDielectric + multiScatteringDielectric;
	#ifdef USE_DIFFUSE_ROUGHNESS
		float dotNV = saturate( dot( geometryNormal, geometryViewDir ) );
		vec3 diffuse = EON_DirectionalAlbedo( material.diffuseColor, material.diffuseRoughness, dotNV ) * ( 1.0 - material.metalness ) * ( 1.0 - totalScatteringDielectric );
	#else
		vec3 diffuse = material.diffuseContribution * ( 1.0 - totalScatteringDielectric );
	#endif
	vec3 cosineWeightedIrradiance = irradiance * RECIPROCAL_PI;
	vec3 indirectSpecular = radiance * singleScattering;
	indirectSpecular += multiScattering * cosineWeightedIrradiance;
	vec3 indirectDiffuse = diffuse * cosineWeightedIrradiance;
	#ifdef USE_SHEEN
		float sheenAlbedo = IBLSheenBRDF( geometryNormal, geometryViewDir, material.sheenRoughness );
		float sheenEnergyComp = 1.0 - max3( material.sheenColor ) * sheenAlbedo;
		indirectSpecular *= sheenEnergyComp;
		indirectDiffuse *= sheenEnergyComp;
	#endif
	reflectedLight.indirectSpecular += indirectSpecular;
	reflectedLight.indirectDiffuse += indirectDiffuse;
}
#define RE_Direct				RE_Direct_Physical
#define RE_Direct_RectArea		RE_Direct_RectArea_Physical
#define RE_IndirectDiffuse		RE_IndirectDiffuse_Physical
#define RE_IndirectSpecular		RE_IndirectSpecular_Physical
float computeSpecularOcclusion( const in float dotNV, const in float ambientOcclusion, const in float roughness ) {
	return saturate( pow( dotNV + ambientOcclusion, exp2( - 16.0 * roughness - 1.0 ) ) - 1.0 + ambientOcclusion );
}`,hy=`
vec3 geometryPosition = - vViewPosition;
vec3 geometryNormal = normal;
vec3 geometryViewDir = ( isOrthographic ) ? vec3( 0, 0, 1 ) : normalize( vViewPosition );
vec3 geometryClearcoatNormal = vec3( 0.0 );
#ifdef USE_CLEARCOAT
	geometryClearcoatNormal = clearcoatNormal;
#endif
#ifdef USE_IRIDESCENCE
	float dotNVi = saturate( dot( normal, geometryViewDir ) );
	if ( material.iridescenceThickness == 0.0 ) {
		material.iridescence = 0.0;
	} else {
		material.iridescence = saturate( material.iridescence );
	}
	if ( material.iridescence > 0.0 ) {
		vec3 iridescenceFresnelDielectric = evalIridescence( 1.0, material.iridescenceIOR, dotNVi, material.iridescenceThickness, material.specularColor );
		vec3 iridescenceFresnelMetallic = evalIridescence( 1.0, material.iridescenceIOR, dotNVi, material.iridescenceThickness, material.diffuseColor );
		material.iridescenceFresnel = mix( iridescenceFresnelDielectric, iridescenceFresnelMetallic, material.metalness );
		material.iridescenceF0Dielectric = Schlick_to_F0( iridescenceFresnelDielectric, 1.0, dotNVi );
		material.iridescenceF0Metallic = Schlick_to_F0( iridescenceFresnelMetallic, 1.0, dotNVi );
	}
#endif
#ifdef STANDARD
	float dotNVms = saturate( dot( geometryNormal, geometryViewDir ) );
	material.dfg = texture2D( dfgLUT, vec2( material.roughness, dotNVms ) ).rg;
	#if ( NUM_SUN_LIGHTS > 0 || NUM_DIR_LIGHTS > 0 || NUM_POINT_LIGHTS > 0 || NUM_SPOT_LIGHTS > 0 )
		float EssMs = material.dfg.x + material.dfg.y;
		material.multiScatteringCompensation = 1.0 + material.specularColorBlended * ( 1.0 / EssMs - 1.0 );
	#endif
#endif
IncidentLight directLight;
#if ( NUM_POINT_LIGHTS > 0 ) && defined( RE_Direct )
	PointLight pointLight;
	#if defined( USE_SHADOWMAP ) && NUM_POINT_LIGHT_SHADOWS > 0
	PointLightShadow pointLightShadow;
	#endif
	#pragma unroll_loop_start
	for ( int i = 0; i < NUM_POINT_LIGHTS; i ++ ) {
		pointLight = pointLights[ i ];
		getPointLightInfo( pointLight, geometryPosition, directLight );
		#if defined( USE_SHADOWMAP ) && ( UNROLLED_LOOP_INDEX < NUM_POINT_LIGHT_SHADOWS ) && ( defined( SHADOWMAP_TYPE_PCF ) || defined( SHADOWMAP_TYPE_BASIC ) )
		pointLightShadow = pointLightShadows[ i ];
		directLight.color *= ( directLight.visible && receiveShadow ) ? getPointShadow( pointShadowMap[ i ], pointLightShadow.shadowMapSize, pointLightShadow.shadowIntensity, pointLightShadow.shadowBias, pointLightShadow.shadowRadius, vPointShadowCoord[ i ], pointLightShadow.shadowCameraNear, pointLightShadow.shadowCameraFar ) : 1.0;
		#endif
		RE_Direct( directLight, geometryPosition, geometryNormal, geometryViewDir, geometryClearcoatNormal, material, reflectedLight );
	}
	#pragma unroll_loop_end
#endif
#if ( NUM_SPOT_LIGHTS > 0 ) && defined( RE_Direct )
	SpotLight spotLight;
	vec4 spotColor;
	vec3 spotLightCoord;
	bool inSpotLightMap;
	#if defined( USE_SHADOWMAP ) && NUM_SPOT_LIGHT_SHADOWS > 0
	SpotLightShadow spotLightShadow;
	#endif
	#pragma unroll_loop_start
	for ( int i = 0; i < NUM_SPOT_LIGHTS; i ++ ) {
		spotLight = spotLights[ i ];
		getSpotLightInfo( spotLight, geometryPosition, directLight );
		#if ( UNROLLED_LOOP_INDEX < NUM_SPOT_LIGHT_SHADOWS_WITH_MAPS )
		#define SPOT_LIGHT_MAP_INDEX UNROLLED_LOOP_INDEX
		#elif ( UNROLLED_LOOP_INDEX < NUM_SPOT_LIGHT_SHADOWS )
		#define SPOT_LIGHT_MAP_INDEX NUM_SPOT_LIGHT_MAPS
		#else
		#define SPOT_LIGHT_MAP_INDEX ( UNROLLED_LOOP_INDEX - NUM_SPOT_LIGHT_SHADOWS + NUM_SPOT_LIGHT_SHADOWS_WITH_MAPS )
		#endif
		#if ( SPOT_LIGHT_MAP_INDEX < NUM_SPOT_LIGHT_MAPS )
			spotLightCoord = vSpotLightCoord[ i ].xyz / vSpotLightCoord[ i ].w;
			inSpotLightMap = all( lessThan( abs( spotLightCoord * 2. - 1. ), vec3( 1.0 ) ) );
			spotColor = texture2D( spotLightMap[ SPOT_LIGHT_MAP_INDEX ], spotLightCoord.xy );
			directLight.color = inSpotLightMap ? directLight.color * spotColor.rgb : directLight.color;
		#endif
		#undef SPOT_LIGHT_MAP_INDEX
		#if defined( USE_SHADOWMAP ) && ( UNROLLED_LOOP_INDEX < NUM_SPOT_LIGHT_SHADOWS )
		spotLightShadow = spotLightShadows[ i ];
		directLight.color *= ( directLight.visible && receiveShadow ) ? getShadow( spotShadowMap[ i ], spotLightShadow.shadowMapSize, spotLightShadow.shadowIntensity, spotLightShadow.shadowBias, spotLightShadow.shadowRadius, vSpotLightCoord[ i ] ) : 1.0;
		#endif
		RE_Direct( directLight, geometryPosition, geometryNormal, geometryViewDir, geometryClearcoatNormal, material, reflectedLight );
	}
	#pragma unroll_loop_end
#endif
#if ( NUM_SUN_LIGHTS > 0 ) && defined( RE_Direct )
	SunLight sunLight;
	#if defined( USE_SHADOWMAP ) && NUM_SUN_LIGHT_SHADOWS > 0
	SunLightShadow sunLightShadow;
	#endif
	#pragma unroll_loop_start
	for ( int i = 0; i < NUM_SUN_LIGHTS; i ++ ) {
		sunLight = sunLights[ i ];
		getSunLightInfo( sunLight, directLight );
		#if defined( USE_SHADOWMAP ) && ( UNROLLED_LOOP_INDEX < NUM_SUN_LIGHT_SHADOWS )
		sunLightShadow = sunLightShadows[ i ];
		directLight.color *= ( directLight.visible && receiveShadow ) ? getSunShadow( sunShadowMap[ i ], sunLightShadow, UNROLLED_LOOP_INDEX ) : 1.0;
		#endif
		RE_Direct( directLight, geometryPosition, geometryNormal, geometryViewDir, geometryClearcoatNormal, material, reflectedLight );
	}
	#pragma unroll_loop_end
#endif
#if ( NUM_DIR_LIGHTS > 0 ) && defined( RE_Direct )
	DirectionalLight directionalLight;
	#if defined( USE_SHADOWMAP ) && NUM_DIR_LIGHT_SHADOWS > 0
	DirectionalLightShadow directionalLightShadow;
	#endif
	#pragma unroll_loop_start
	for ( int i = 0; i < NUM_DIR_LIGHTS; i ++ ) {
		directionalLight = directionalLights[ i ];
		getDirectionalLightInfo( directionalLight, directLight );
		#if defined( USE_SHADOWMAP ) && ( UNROLLED_LOOP_INDEX < NUM_DIR_LIGHT_SHADOWS )
		directionalLightShadow = directionalLightShadows[ i ];
		directLight.color *= ( directLight.visible && receiveShadow ) ? getShadow( directionalShadowMap[ i ], directionalLightShadow.shadowMapSize, directionalLightShadow.shadowIntensity, directionalLightShadow.shadowBias, directionalLightShadow.shadowRadius, vDirectionalShadowCoord[ i ] ) : 1.0;
		#endif
		RE_Direct( directLight, geometryPosition, geometryNormal, geometryViewDir, geometryClearcoatNormal, material, reflectedLight );
	}
	#pragma unroll_loop_end
#endif
#if ( NUM_RECT_AREA_LIGHTS > 0 ) && defined( RE_Direct_RectArea )
	RectAreaLight rectAreaLight;
	#pragma unroll_loop_start
	for ( int i = 0; i < NUM_RECT_AREA_LIGHTS; i ++ ) {
		rectAreaLight = rectAreaLights[ i ];
		RE_Direct_RectArea( rectAreaLight, geometryPosition, geometryNormal, geometryViewDir, geometryClearcoatNormal, material, reflectedLight );
	}
	#pragma unroll_loop_end
#endif
#if defined( RE_IndirectDiffuse )
	vec3 iblIrradiance = vec3( 0.0 );
	vec3 irradiance = getAmbientLightIrradiance( ambientLightColor );
	#if defined( USE_LIGHT_PROBES )
		irradiance += getLightProbeIrradiance( lightProbe, geometryNormal );
	#endif
	#if ( NUM_HEMI_LIGHTS > 0 )
		#pragma unroll_loop_start
		for ( int i = 0; i < NUM_HEMI_LIGHTS; i ++ ) {
			irradiance += getHemisphereLightIrradiance( hemisphereLights[ i ], geometryNormal );
		}
		#pragma unroll_loop_end
	#endif
	#if NUM_LIGHT_PROBE_GRIDS > 0
		vec3 probeWorldPos = ( ( vec4( geometryPosition, 1.0 ) - viewMatrix[ 3 ] ) * viewMatrix ).xyz;
		vec3 probeWorldNormal = transformNormalByInverseViewMatrix( geometryNormal, viewMatrix );
		int probeGrid = - 1;
		#pragma unroll_loop_start
		for ( int i = 0; i < NUM_LIGHT_PROBE_GRIDS; i ++ ) {
			if ( isInsideLightProbeGrid( probeWorldPos, probeWorldNormal, probesMin[ i ], probesMax[ i ], probesResolution[ i ] ) ) probeGrid = UNROLLED_LOOP_INDEX;
		}
		#pragma unroll_loop_end
		#pragma unroll_loop_start
		for ( int i = 0; i < NUM_LIGHT_PROBE_GRIDS; i ++ ) {
			if ( probeGrid == UNROLLED_LOOP_INDEX ) irradiance += getLightProbeGridIrradiance( probesSH[ i ], probesMin[ i ], probesMax[ i ], probesResolution[ i ], probeWorldPos, probeWorldNormal );
		}
		#pragma unroll_loop_end
	#endif
#endif
#if defined( RE_IndirectSpecular )
	vec3 radiance = vec3( 0.0 );
	vec3 clearcoatRadiance = vec3( 0.0 );
#endif`,uy=`#if defined( RE_IndirectDiffuse )
	#ifdef USE_LIGHTMAP
		vec4 lightMapTexel = texture2D( lightMap, vLightMapUv );
		vec3 lightMapIrradiance = lightMapTexel.rgb * lightMapIntensity;
		irradiance += lightMapIrradiance;
	#endif
	#if defined( USE_ENVMAP ) && defined( ENVMAP_TYPE_PMREM )
		#if defined( STANDARD ) || defined( LAMBERT ) || defined( PHONG )
			iblIrradiance += getIBLIrradiance( geometryNormal );
		#endif
	#endif
#endif
#if defined( USE_ENVMAP ) && defined( RE_IndirectSpecular )
	#ifdef USE_ANISOTROPY
		vec3 iblRadiance = getIBLAnisotropyRadiance( geometryViewDir, geometryNormal, material.roughness, material.anisotropyB, material.anisotropy );
	#else
		vec3 iblRadiance = getIBLRadiance( geometryViewDir, geometryNormal, material.roughness );
	#endif
	#ifdef USE_RETROREFLECTION
		#ifdef USE_ANISOTROPY
			vec3 retroIBLRadiance = getIBLAnisotropyRetroRadiance( geometryViewDir, geometryNormal, material.roughness, material.anisotropyB, material.anisotropy );
		#else
			vec3 retroIBLRadiance = getIBLRetroRadiance( geometryViewDir, geometryNormal, material.roughness );
		#endif
		iblRadiance = mix( iblRadiance, retroIBLRadiance, saturate( material.retroreflectivity ) );
	#endif
	radiance += iblRadiance;
	#ifdef USE_CLEARCOAT
		clearcoatRadiance += getIBLRadiance( geometryViewDir, geometryClearcoatNormal, material.clearcoatRoughness );
	#endif
#endif`,dy=`#if defined( RE_IndirectDiffuse )
	#if defined( LAMBERT ) || defined( PHONG )
		irradiance += iblIrradiance;
	#endif
	RE_IndirectDiffuse( irradiance, geometryPosition, geometryNormal, geometryViewDir, geometryClearcoatNormal, material, reflectedLight );
#endif
#if defined( RE_IndirectSpecular )
	RE_IndirectSpecular( radiance, iblIrradiance, clearcoatRadiance, geometryPosition, geometryNormal, geometryViewDir, geometryClearcoatNormal, material, reflectedLight );
#endif`,fy=`#if NUM_LIGHT_PROBE_GRIDS > 0
uniform highp sampler3D probesSH[ NUM_LIGHT_PROBE_GRIDS ];
uniform vec3 probesMin[ NUM_LIGHT_PROBE_GRIDS ];
uniform vec3 probesMax[ NUM_LIGHT_PROBE_GRIDS ];
uniform vec3 probesResolution[ NUM_LIGHT_PROBE_GRIDS ];
bool isInsideLightProbeGrid( vec3 worldPos, vec3 worldNormal, vec3 probesMin, vec3 probesMax, vec3 probesResolution ) {
	vec3 spacing = ( probesMax - probesMin ) / probesResolution;
	vec3 samplePos = worldPos + worldNormal * spacing * 0.5;
	vec3 margin = spacing * 0.01;
	return all( greaterThanEqual( samplePos, probesMin - margin ) ) && all( lessThanEqual( samplePos, probesMax + margin ) );
}
vec3 getLightProbeGridIrradiance( highp sampler3D probesSH, vec3 probesMin, vec3 probesMax, vec3 probesResolution, vec3 worldPos, vec3 worldNormal ) {
	vec3 res = probesResolution;
	vec3 gridRange = probesMax - probesMin;
	vec3 probeSpacing = gridRange / res;
	vec3 samplePos = worldPos + worldNormal * probeSpacing * 0.5;
	vec3 uvw = clamp( ( samplePos - probesMin ) / gridRange, 0.5 / res, 1.0 - 0.5 / res );
	float nz          = res.z;
	float paddedSlices = nz + 2.0;
	float atlasDepth  = 7.0 * paddedSlices;
	float uvZBase     = uvw.z * nz + 1.0;
	vec4 s0 = texture( probesSH, vec3( uvw.xy, ( uvZBase                       ) / atlasDepth ) );
	vec4 s1 = texture( probesSH, vec3( uvw.xy, ( uvZBase +       paddedSlices   ) / atlasDepth ) );
	vec4 s2 = texture( probesSH, vec3( uvw.xy, ( uvZBase + 2.0 * paddedSlices   ) / atlasDepth ) );
	vec4 s3 = texture( probesSH, vec3( uvw.xy, ( uvZBase + 3.0 * paddedSlices   ) / atlasDepth ) );
	vec4 s4 = texture( probesSH, vec3( uvw.xy, ( uvZBase + 4.0 * paddedSlices   ) / atlasDepth ) );
	vec4 s5 = texture( probesSH, vec3( uvw.xy, ( uvZBase + 5.0 * paddedSlices   ) / atlasDepth ) );
	vec4 s6 = texture( probesSH, vec3( uvw.xy, ( uvZBase + 6.0 * paddedSlices   ) / atlasDepth ) );
	vec3 c0 = s0.xyz;
	vec3 c1 = vec3( s0.w, s1.xy );
	vec3 c2 = vec3( s1.zw, s2.x );
	vec3 c3 = s2.yzw;
	vec3 c4 = s3.xyz;
	vec3 c5 = vec3( s3.w, s4.xy );
	vec3 c6 = vec3( s4.zw, s5.x );
	vec3 c7 = s5.yzw;
	vec3 c8 = s6.xyz;
	float x = worldNormal.x, y = worldNormal.y, z = worldNormal.z;
	vec3 result = c0 * 0.886227;
	result += c1 * 2.0 * 0.511664 * y;
	result += c2 * 2.0 * 0.511664 * z;
	result += c3 * 2.0 * 0.511664 * x;
	result += c4 * 2.0 * 0.429043 * x * y;
	result += c5 * 2.0 * 0.429043 * y * z;
	result += c6 * ( 0.743125 * z * z - 0.247708 );
	result += c7 * 2.0 * 0.429043 * x * z;
	result += c8 * 0.429043 * ( x * x - y * y );
	return max( result, vec3( 0.0 ) );
}
#endif`,py=`#if defined( USE_LOGARITHMIC_DEPTH_BUFFER )
	gl_FragDepth = vIsPerspective == 0.0 ? gl_FragCoord.z : log2( vFragDepth ) * logDepthBufFC * 0.5;
#endif`,my=`#if defined( USE_LOGARITHMIC_DEPTH_BUFFER )
	uniform float logDepthBufFC;
	varying float vFragDepth;
	varying float vIsPerspective;
#endif`,gy=`#ifdef USE_LOGARITHMIC_DEPTH_BUFFER
	varying float vFragDepth;
	varying float vIsPerspective;
#endif`,vy=`#ifdef USE_LOGARITHMIC_DEPTH_BUFFER
	vFragDepth = 1.0 + gl_Position.w;
	vIsPerspective = float( isPerspectiveMatrix( projectionMatrix ) );
#endif`,yy=`#ifdef USE_MAP
	vec4 sampledDiffuseColor = texture2D( map, vMapUv );
	#ifdef DECODE_VIDEO_TEXTURE
		sampledDiffuseColor = sRGBTransferEOTF( sampledDiffuseColor );
	#endif
	diffuseColor *= sampledDiffuseColor;
#endif`,xy=`#ifdef USE_MAP
	uniform sampler2D map;
#endif`,_y=`#if defined( USE_MAP ) || defined( USE_ALPHAMAP )
	#if defined( USE_POINTS_UV )
		vec2 uv = vUv;
	#else
		vec2 uv = ( uvTransform * vec3( gl_PointCoord.x, 1.0 - gl_PointCoord.y, 1 ) ).xy;
	#endif
#endif
#ifdef USE_MAP
	diffuseColor *= texture2D( map, uv );
#endif
#ifdef USE_ALPHAMAP
	diffuseColor.a *= texture2D( alphaMap, uv ).g;
#endif`,by=`#if defined( USE_POINTS_UV )
	varying vec2 vUv;
#else
	#if defined( USE_MAP ) || defined( USE_ALPHAMAP )
		uniform mat3 uvTransform;
	#endif
#endif
#ifdef USE_MAP
	uniform sampler2D map;
#endif
#ifdef USE_ALPHAMAP
	uniform sampler2D alphaMap;
#endif`,Sy=`float metalnessFactor = metalness;
#ifdef USE_METALNESSMAP
	vec4 texelMetalness = texture2D( metalnessMap, vMetalnessMapUv );
	metalnessFactor *= texelMetalness.b;
#endif`,My=`#ifdef USE_METALNESSMAP
	uniform sampler2D metalnessMap;
#endif`,wy=`#ifdef USE_INSTANCING_MORPH
	float morphTargetInfluences[ MORPHTARGETS_COUNT ];
	float morphTargetBaseInfluence = texelFetch( morphTexture, ivec2( 0, gl_InstanceID ), 0 ).r;
	for ( int i = 0; i < MORPHTARGETS_COUNT; i ++ ) {
		morphTargetInfluences[i] =  texelFetch( morphTexture, ivec2( i + 1, gl_InstanceID ), 0 ).r;
	}
#endif`,Ty=`#if defined( USE_MORPHCOLORS )
	#if defined( USE_COLOR_ALPHA )
		vColor *= morphTargetBaseInfluence;
	#elif defined( USE_COLOR )
		vColor.rgb *= morphTargetBaseInfluence;
	#endif
	for ( int i = 0; i < MORPHTARGETS_COUNT; i ++ ) {
		#if defined( USE_COLOR_ALPHA )
			if ( morphTargetInfluences[ i ] != 0.0 ) vColor += getMorph( gl_VertexID, i, 2 ) * morphTargetInfluences[ i ];
		#elif defined( USE_COLOR )
			if ( morphTargetInfluences[ i ] != 0.0 ) vColor.rgb += getMorph( gl_VertexID, i, 2 ).rgb * morphTargetInfluences[ i ];
		#endif
	}
#endif`,Ey=`#ifdef USE_MORPHNORMALS
	objectNormal *= morphTargetBaseInfluence;
	for ( int i = 0; i < MORPHTARGETS_COUNT; i ++ ) {
		if ( morphTargetInfluences[ i ] != 0.0 ) objectNormal += getMorph( gl_VertexID, i, 1 ).xyz * morphTargetInfluences[ i ];
	}
#endif`,Ay=`#ifdef USE_MORPHTARGETS
	#ifndef USE_INSTANCING_MORPH
		uniform float morphTargetBaseInfluence;
		uniform float morphTargetInfluences[ MORPHTARGETS_COUNT ];
	#endif
	uniform sampler2DArray morphTargetsTexture;
	uniform ivec2 morphTargetsTextureSize;
	vec4 getMorph( const in int vertexIndex, const in int morphTargetIndex, const in int offset ) {
		int texelIndex = vertexIndex * MORPHTARGETS_TEXTURE_STRIDE + offset;
		int y = texelIndex / morphTargetsTextureSize.x;
		int x = texelIndex - y * morphTargetsTextureSize.x;
		ivec3 morphUV = ivec3( x, y, morphTargetIndex );
		return texelFetch( morphTargetsTexture, morphUV, 0 );
	}
#endif`,Ry=`#ifdef USE_MORPHTARGETS
	transformed *= morphTargetBaseInfluence;
	for ( int i = 0; i < MORPHTARGETS_COUNT; i ++ ) {
		if ( morphTargetInfluences[ i ] != 0.0 ) transformed += getMorph( gl_VertexID, i, 0 ).xyz * morphTargetInfluences[ i ];
	}
#endif`,Cy=`float faceDirection = gl_FrontFacing ? 1.0 : - 1.0;
#ifdef FLAT_SHADED
	vec3 fdx = dFdx( vViewPosition );
	vec3 fdy = dFdy( vViewPosition );
	vec3 normal = normalize( cross( fdx, fdy ) );
#else
	vec3 normal = normalize( vNormal );
	#ifdef DOUBLE_SIDED
		normal *= faceDirection;
	#endif
#endif
#if defined( USE_NORMALMAP_TANGENTSPACE ) || defined( USE_CLEARCOAT_NORMALMAP ) || defined( USE_ANISOTROPY )
	#ifdef USE_TANGENT
		mat3 tbn = mat3( normalize( vTangent ), normalize( vBitangent ), normal );
	#else
		mat3 tbn = getTangentFrame( - vViewPosition, normal,
		#if defined( USE_NORMALMAP )
			vNormalMapUv
		#elif defined( USE_CLEARCOAT_NORMALMAP )
			vClearcoatNormalMapUv
		#else
			vUv
		#endif
		);
	#endif
	#ifdef DOUBLE_SIDED
		tbn[0] *= faceDirection;
		tbn[1] *= faceDirection;
	#endif
#endif
#ifdef USE_CLEARCOAT_NORMALMAP
	#ifdef USE_TANGENT
		mat3 tbn2 = mat3( normalize( vTangent ), normalize( vBitangent ), normal );
	#else
		mat3 tbn2 = getTangentFrame( - vViewPosition, normal, vClearcoatNormalMapUv );
	#endif
	#ifdef DOUBLE_SIDED
		tbn2[0] *= faceDirection;
		tbn2[1] *= faceDirection;
	#endif
#endif
vec3 nonPerturbedNormal = normal;`,Py=`#ifdef USE_NORMALMAP_OBJECTSPACE
	normal = texture2D( normalMap, vNormalMapUv ).xyz * 2.0 - 1.0;
	#ifdef FLIP_SIDED
		normal = - normal;
	#endif
	#ifdef DOUBLE_SIDED
		normal = normal * faceDirection;
	#endif
	normal = normalize( normalMatrix * normal );
#elif defined( USE_NORMALMAP_TANGENTSPACE )
	vec3 mapN = texture2D( normalMap, vNormalMapUv ).xyz * 2.0 - 1.0;
	#if defined( USE_PACKED_NORMALMAP )
		mapN = vec3( mapN.xy, sqrt( saturate( 1.0 - dot( mapN.xy, mapN.xy ) ) ) );
	#endif
	mapN.xy *= normalScale;
	normal = normalize( tbn * mapN );
#elif defined( USE_BUMPMAP )
	normal = perturbNormalArb( - vViewPosition, normal, dHdxy_fwd(), faceDirection );
#endif`,Iy=`#ifndef FLAT_SHADED
	varying vec3 vNormal;
	#ifdef USE_TANGENT
		varying vec3 vTangent;
		varying vec3 vBitangent;
	#endif
#endif`,Dy=`#ifndef FLAT_SHADED
	varying vec3 vNormal;
	#ifdef USE_TANGENT
		varying vec3 vTangent;
		varying vec3 vBitangent;
	#endif
#endif`,Ly=`#ifndef FLAT_SHADED
	vNormal = normalize( transformedNormal );
	#ifdef USE_TANGENT
		vTangent = normalize( transformedTangent );
		vBitangent = normalize( cross( vNormal, vTangent ) * tangent.w );
		#ifdef FLIP_SIDED
			vBitangent = - vBitangent;
		#endif
	#endif
#endif`,Uy=`#ifdef USE_NORMALMAP
	uniform sampler2D normalMap;
	uniform vec2 normalScale;
#endif
#ifdef USE_NORMALMAP_OBJECTSPACE
	uniform mat3 normalMatrix;
#endif
#if ! defined ( USE_TANGENT ) && ( defined ( USE_NORMALMAP_TANGENTSPACE ) || defined ( USE_CLEARCOAT_NORMALMAP ) || defined( USE_ANISOTROPY ) )
	mat3 getTangentFrame( vec3 eye_pos, vec3 surf_norm, vec2 uv ) {
		vec3 q0 = dFdx( eye_pos.xyz );
		vec3 q1 = dFdy( eye_pos.xyz );
		vec2 st0 = dFdx( uv.st );
		vec2 st1 = dFdy( uv.st );
		vec3 N = surf_norm;
		vec3 q1perp = cross( q1, N );
		vec3 q0perp = cross( N, q0 );
		vec3 T = q1perp * st0.x + q0perp * st1.x;
		vec3 B = q1perp * st0.y + q0perp * st1.y;
		float det = max( dot( T, T ), dot( B, B ) );
		float scale = ( det == 0.0 ) ? 0.0 : inversesqrt( det );
		return mat3( T * scale, B * scale, N );
	}
#endif`,Ny=`#ifdef USE_CLEARCOAT
	vec3 clearcoatNormal = nonPerturbedNormal;
#endif`,ky=`#ifdef USE_CLEARCOAT_NORMALMAP
	vec3 clearcoatMapN = texture2D( clearcoatNormalMap, vClearcoatNormalMapUv ).xyz * 2.0 - 1.0;
	clearcoatMapN.xy *= clearcoatNormalScale;
	clearcoatNormal = normalize( tbn2 * clearcoatMapN );
#endif`,Fy=`#ifdef USE_CLEARCOATMAP
	uniform sampler2D clearcoatMap;
#endif
#ifdef USE_CLEARCOAT_NORMALMAP
	uniform sampler2D clearcoatNormalMap;
	uniform vec2 clearcoatNormalScale;
#endif
#ifdef USE_CLEARCOAT_ROUGHNESSMAP
	uniform sampler2D clearcoatRoughnessMap;
#endif`,zy=`#ifdef USE_IRIDESCENCEMAP
	uniform sampler2D iridescenceMap;
#endif
#ifdef USE_IRIDESCENCE_THICKNESSMAP
	uniform sampler2D iridescenceThicknessMap;
#endif`,Oy=`#ifdef OPAQUE
diffuseColor.a = 1.0;
#endif
#ifdef USE_TRANSMISSION
diffuseColor.a *= material.transmissionAlpha;
#endif
gl_FragColor = vec4( outgoingLight, diffuseColor.a );`,By=`vec3 packNormalToRGB( const in vec3 normal ) {
	return normalize( normal ) * 0.5 + 0.5;
}
vec3 unpackRGBToNormal( const in vec3 rgb ) {
	return 2.0 * rgb.xyz - 1.0;
}
const float PackUpscale = 256. / 255.;const float UnpackDownscale = 255. / 256.;const float ShiftRight8 = 1. / 256.;
const float Inv255 = 1. / 255.;
const vec4 PackFactors = vec4( 1.0, 256.0, 256.0 * 256.0, 256.0 * 256.0 * 256.0 );
const vec2 UnpackFactors2 = vec2( UnpackDownscale, 1.0 / PackFactors.g );
const vec3 UnpackFactors3 = vec3( UnpackDownscale / PackFactors.rg, 1.0 / PackFactors.b );
const vec4 UnpackFactors4 = vec4( UnpackDownscale / PackFactors.rgb, 1.0 / PackFactors.a );
vec4 packDepthToRGBA( const in float v ) {
	if( v <= 0.0 )
		return vec4( 0., 0., 0., 0. );
	if( v >= 1.0 )
		return vec4( 1., 1., 1., 1. );
	float vuf;
	float af = modf( v * PackFactors.a, vuf );
	float bf = modf( vuf * ShiftRight8, vuf );
	float gf = modf( vuf * ShiftRight8, vuf );
	return vec4( vuf * Inv255, gf * PackUpscale, bf * PackUpscale, af );
}
vec3 packDepthToRGB( const in float v ) {
	if( v <= 0.0 )
		return vec3( 0., 0., 0. );
	if( v >= 1.0 )
		return vec3( 1., 1., 1. );
	float vuf;
	float bf = modf( v * PackFactors.b, vuf );
	float gf = modf( vuf * ShiftRight8, vuf );
	return vec3( vuf * Inv255, gf * PackUpscale, bf );
}
vec2 packDepthToRG( const in float v ) {
	if( v <= 0.0 )
		return vec2( 0., 0. );
	if( v >= 1.0 )
		return vec2( 1., 1. );
	float vuf;
	float gf = modf( v * 256., vuf );
	return vec2( vuf * Inv255, gf );
}
float unpackRGBAToDepth( const in vec4 v ) {
	return dot( v, UnpackFactors4 );
}
float unpackRGBToDepth( const in vec3 v ) {
	return dot( v, UnpackFactors3 );
}
float unpackRGToDepth( const in vec2 v ) {
	return v.r * UnpackFactors2.r + v.g * UnpackFactors2.g;
}
vec4 pack2HalfToRGBA( const in vec2 v ) {
	vec4 r = vec4( v.x, fract( v.x * 255.0 ), v.y, fract( v.y * 255.0 ) );
	return vec4( r.x - r.y / 255.0, r.y, r.z - r.w / 255.0, r.w );
}
vec2 unpackRGBATo2Half( const in vec4 v ) {
	return vec2( v.x + ( v.y / 255.0 ), v.z + ( v.w / 255.0 ) );
}
float viewZToOrthographicDepth( const in float viewZ, const in float near, const in float far ) {
	return ( viewZ + near ) / ( near - far );
}
float orthographicDepthToViewZ( const in float depth, const in float near, const in float far ) {
	#ifdef USE_REVERSED_DEPTH_BUFFER
	
		return depth * ( far - near ) - far;
	#else
		return depth * ( near - far ) - near;
	#endif
}
float viewZToPerspectiveDepth( const in float viewZ, const in float near, const in float far ) {
	return ( ( near + viewZ ) * far ) / ( ( far - near ) * viewZ );
}
float perspectiveDepthToViewZ( const in float depth, const in float near, const in float far ) {
	
	#ifdef USE_REVERSED_DEPTH_BUFFER
		return ( near * far ) / ( ( near - far ) * depth - near );
	#else
		return ( near * far ) / ( ( far - near ) * depth - far );
	#endif
}`,Hy=`#ifdef PREMULTIPLIED_ALPHA
	gl_FragColor.rgb *= gl_FragColor.a;
#endif`,Vy=`vec4 mvPosition = vec4( transformed, 1.0 );
#ifdef USE_BATCHING
	mvPosition = batchingMatrix * mvPosition;
#endif
#ifdef USE_INSTANCING
	mvPosition = instanceMatrix * mvPosition;
#endif
mvPosition = modelViewMatrix * mvPosition;
gl_Position = projectionMatrix * mvPosition;`,Gy=`#ifdef DITHERING
	gl_FragColor.rgb = dithering( gl_FragColor.rgb );
#endif`,Wy=`#ifdef DITHERING
	vec3 dithering( vec3 color ) {
		float grid_position = rand( gl_FragCoord.xy );
		vec3 dither_shift_RGB = vec3( 0.25 / 255.0, -0.25 / 255.0, 0.25 / 255.0 );
		dither_shift_RGB = mix( 2.0 * dither_shift_RGB, -2.0 * dither_shift_RGB, grid_position );
		return color + dither_shift_RGB;
	}
#endif`,Xy=`float roughnessFactor = roughness;
#ifdef USE_ROUGHNESSMAP
	vec4 texelRoughness = texture2D( roughnessMap, vRoughnessMapUv );
	roughnessFactor *= texelRoughness.g;
#endif`,qy=`#ifdef USE_ROUGHNESSMAP
	uniform sampler2D roughnessMap;
#endif`,Yy=`#if NUM_SPOT_LIGHT_COORDS > 0
	varying vec4 vSpotLightCoord[ NUM_SPOT_LIGHT_COORDS ];
#endif
#if NUM_SPOT_LIGHT_MAPS > 0
	uniform sampler2D spotLightMap[ NUM_SPOT_LIGHT_MAPS ];
#endif
#ifdef USE_SHADOWMAP
	#if NUM_SUN_LIGHT_SHADOWS > 0
		#define SUN_LIGHT_CASCADES 2
		#if defined( SHADOWMAP_TYPE_PCF )
			uniform sampler2DShadow sunShadowMap[ NUM_SUN_LIGHT_SHADOWS ];
		#else
			uniform sampler2D sunShadowMap[ NUM_SUN_LIGHT_SHADOWS ];
		#endif
		uniform mat4 sunShadowMatrix[ NUM_SUN_LIGHT_SHADOWS * SUN_LIGHT_CASCADES ];
		uniform vec4 sunShadowCascade[ NUM_SUN_LIGHT_SHADOWS * SUN_LIGHT_CASCADES ];
		varying vec4 vSunShadowWorldPosition;
		varying vec3 vSunShadowWorldNormal;
		struct SunLightShadow {
			float shadowIntensity;
			float shadowBias;
			float shadowNormalBias;
			float shadowRadius;
			vec2 shadowMapSize;
		};
		uniform SunLightShadow sunLightShadows[ NUM_SUN_LIGHT_SHADOWS ];
	#endif
	#if NUM_DIR_LIGHT_SHADOWS > 0
		#if defined( SHADOWMAP_TYPE_PCF )
			uniform sampler2DShadow directionalShadowMap[ NUM_DIR_LIGHT_SHADOWS ];
		#else
			uniform sampler2D directionalShadowMap[ NUM_DIR_LIGHT_SHADOWS ];
		#endif
		varying vec4 vDirectionalShadowCoord[ NUM_DIR_LIGHT_SHADOWS ];
		struct DirectionalLightShadow {
			float shadowIntensity;
			float shadowBias;
			float shadowNormalBias;
			float shadowRadius;
			vec2 shadowMapSize;
		};
		uniform DirectionalLightShadow directionalLightShadows[ NUM_DIR_LIGHT_SHADOWS ];
	#endif
	#if NUM_SPOT_LIGHT_SHADOWS > 0
		#if defined( SHADOWMAP_TYPE_PCF )
			uniform sampler2DShadow spotShadowMap[ NUM_SPOT_LIGHT_SHADOWS ];
		#else
			uniform sampler2D spotShadowMap[ NUM_SPOT_LIGHT_SHADOWS ];
		#endif
		struct SpotLightShadow {
			float shadowIntensity;
			float shadowBias;
			float shadowNormalBias;
			float shadowRadius;
			vec2 shadowMapSize;
		};
		uniform SpotLightShadow spotLightShadows[ NUM_SPOT_LIGHT_SHADOWS ];
	#endif
	#if NUM_POINT_LIGHT_SHADOWS > 0
		#if defined( SHADOWMAP_TYPE_PCF )
			uniform samplerCubeShadow pointShadowMap[ NUM_POINT_LIGHT_SHADOWS ];
		#elif defined( SHADOWMAP_TYPE_BASIC )
			uniform samplerCube pointShadowMap[ NUM_POINT_LIGHT_SHADOWS ];
		#endif
		varying vec4 vPointShadowCoord[ NUM_POINT_LIGHT_SHADOWS ];
		struct PointLightShadow {
			float shadowIntensity;
			float shadowBias;
			float shadowNormalBias;
			float shadowRadius;
			vec2 shadowMapSize;
			float shadowCameraNear;
			float shadowCameraFar;
		};
		uniform PointLightShadow pointLightShadows[ NUM_POINT_LIGHT_SHADOWS ];
	#endif
	#if defined( SHADOWMAP_TYPE_PCF )
		float interleavedGradientNoise( vec2 position ) {
			return fract( 52.9829189 * fract( dot( position, vec2( 0.06711056, 0.00583715 ) ) ) );
		}
		vec2 vogelDiskSample( int sampleIndex, int samplesCount, float phi ) {
			const float goldenAngle = 2.399963229728653;
			float r = sqrt( ( float( sampleIndex ) + 0.5 ) / float( samplesCount ) );
			float theta = float( sampleIndex ) * goldenAngle + phi;
			return vec2( cos( theta ), sin( theta ) ) * r;
		}
	#endif
	#if defined( SHADOWMAP_TYPE_PCF )
		float getShadow( sampler2DShadow shadowMap, vec2 shadowMapSize, float shadowIntensity, float shadowBias, float shadowRadius, vec4 shadowCoord ) {
			float shadow = 1.0;
			shadowCoord.xyz /= shadowCoord.w;
			#ifdef USE_REVERSED_DEPTH_BUFFER
				shadowCoord.z -= shadowBias;
			#else
				shadowCoord.z += shadowBias;
			#endif
			bool inFrustum = shadowCoord.x >= 0.0 && shadowCoord.x <= 1.0 && shadowCoord.y >= 0.0 && shadowCoord.y <= 1.0;
			bool frustumTest = inFrustum && shadowCoord.z <= 1.0;
			if ( frustumTest ) {
				vec2 texelSize = vec2( 1.0 ) / shadowMapSize;
				vec2 radius = shadowRadius * texelSize;
				float phi = interleavedGradientNoise( gl_FragCoord.xy ) * PI2;
				shadow = (
					texture( shadowMap, vec3( shadowCoord.xy + vogelDiskSample( 0, 5, phi ) * radius, shadowCoord.z ) ) +
					texture( shadowMap, vec3( shadowCoord.xy + vogelDiskSample( 1, 5, phi ) * radius, shadowCoord.z ) ) +
					texture( shadowMap, vec3( shadowCoord.xy + vogelDiskSample( 2, 5, phi ) * radius, shadowCoord.z ) ) +
					texture( shadowMap, vec3( shadowCoord.xy + vogelDiskSample( 3, 5, phi ) * radius, shadowCoord.z ) ) +
					texture( shadowMap, vec3( shadowCoord.xy + vogelDiskSample( 4, 5, phi ) * radius, shadowCoord.z ) )
				) * 0.2;
			}
			return mix( 1.0, shadow, shadowIntensity );
		}
	#elif defined( SHADOWMAP_TYPE_VSM )
		float getShadow( sampler2D shadowMap, vec2 shadowMapSize, float shadowIntensity, float shadowBias, float shadowRadius, vec4 shadowCoord ) {
			float shadow = 1.0;
			shadowCoord.xyz /= shadowCoord.w;
			#ifdef USE_REVERSED_DEPTH_BUFFER
				shadowCoord.z -= shadowBias;
			#else
				shadowCoord.z += shadowBias;
			#endif
			bool inFrustum = shadowCoord.x >= 0.0 && shadowCoord.x <= 1.0 && shadowCoord.y >= 0.0 && shadowCoord.y <= 1.0;
			bool frustumTest = inFrustum && shadowCoord.z <= 1.0;
			if ( frustumTest ) {
				vec2 distribution = texture2D( shadowMap, shadowCoord.xy ).rg;
				float mean = distribution.x;
				float variance = distribution.y * distribution.y;
				#ifdef USE_REVERSED_DEPTH_BUFFER
					float hard_shadow = step( mean, shadowCoord.z );
				#else
					float hard_shadow = step( shadowCoord.z, mean );
				#endif
				
				if ( hard_shadow == 1.0 ) {
					shadow = 1.0;
				} else {
					variance = max( variance, 0.0000001 );
					float d = shadowCoord.z - mean;
					float p_max = variance / ( variance + d * d );
					p_max = clamp( ( p_max - 0.3 ) / 0.65, 0.0, 1.0 );
					shadow = max( hard_shadow, p_max );
				}
			}
			return mix( 1.0, shadow, shadowIntensity );
		}
	#else
		float getShadow( sampler2D shadowMap, vec2 shadowMapSize, float shadowIntensity, float shadowBias, float shadowRadius, vec4 shadowCoord ) {
			float shadow = 1.0;
			shadowCoord.xyz /= shadowCoord.w;
			#ifdef USE_REVERSED_DEPTH_BUFFER
				shadowCoord.z -= shadowBias;
			#else
				shadowCoord.z += shadowBias;
			#endif
			bool inFrustum = shadowCoord.x >= 0.0 && shadowCoord.x <= 1.0 && shadowCoord.y >= 0.0 && shadowCoord.y <= 1.0;
			bool frustumTest = inFrustum && shadowCoord.z <= 1.0;
			if ( frustumTest ) {
				float depth = texture2D( shadowMap, shadowCoord.xy ).r;
				#ifdef USE_REVERSED_DEPTH_BUFFER
					shadow = step( depth, shadowCoord.z );
				#else
					shadow = step( shadowCoord.z, depth );
				#endif
			}
			return mix( 1.0, shadow, shadowIntensity );
		}
	#endif
	#if NUM_SUN_LIGHT_SHADOWS > 0
		float getSunShadow(
			#if defined( SHADOWMAP_TYPE_PCF )
				sampler2DShadow shadowMap,
			#else
				sampler2D shadowMap,
			#endif
			SunLightShadow sunLightShadow,
			int shadowIndex
		) {
			vec4 shadowWorldPosition = vec4( vSunShadowWorldPosition.xyz + vSunShadowWorldNormal * sunLightShadow.shadowNormalBias, 1.0 );
			float viewDepth = vSunShadowWorldPosition.w;
			int cascadeOffset = shadowIndex * SUN_LIGHT_CASCADES;
			float shadow = 1.0;
			for ( int i = SUN_LIGHT_CASCADES - 1; i >= 0; i -- ) {
				vec4 cascade = sunShadowCascade[ cascadeOffset + i ];
				if ( viewDepth >= cascade.x && viewDepth < cascade.y ) {
					float cascadeShadow = getShadow(
						shadowMap,
						sunLightShadow.shadowMapSize,
						sunLightShadow.shadowIntensity,
						sunLightShadow.shadowBias,
						sunLightShadow.shadowRadius,
						sunShadowMatrix[ cascadeOffset + i ] * shadowWorldPosition
					);
					shadow = mix( cascadeShadow, shadow, smoothstep( cascade.z, cascade.y, viewDepth ) );
				}
			}
			return shadow;
		}
	#endif
	#if NUM_POINT_LIGHT_SHADOWS > 0
	#if defined( SHADOWMAP_TYPE_PCF )
	float getPointShadow( samplerCubeShadow shadowMap, vec2 shadowMapSize, float shadowIntensity, float shadowBias, float shadowRadius, vec4 shadowCoord, float shadowCameraNear, float shadowCameraFar ) {
		float shadow = 1.0;
		vec3 lightToPosition = shadowCoord.xyz;
		vec3 bd3D = normalize( lightToPosition );
		vec3 absVec = abs( lightToPosition );
		float viewSpaceZ = max( max( absVec.x, absVec.y ), absVec.z );
		if ( viewSpaceZ - shadowCameraFar <= 0.0 && viewSpaceZ - shadowCameraNear >= 0.0 ) {
			float lightDistance = length( lightToPosition );
			float depthRange = shadowCameraFar - shadowCameraNear;
			#ifdef USE_REVERSED_DEPTH_BUFFER
				float depthA = - shadowCameraNear / depthRange - shadowBias;
				float depthB = shadowCameraNear * shadowCameraFar / ( depthRange * lightDistance );
			#else
				float depthA = shadowCameraFar / depthRange + shadowBias;
				float depthB = - shadowCameraNear * shadowCameraFar / ( depthRange * lightDistance );
			#endif
			float texelSize = shadowRadius / shadowMapSize.x;
			vec3 absDir = abs( bd3D );
			vec3 tangent = absDir.x > absDir.z ? vec3( 0.0, 1.0, 0.0 ) : vec3( 1.0, 0.0, 0.0 );
			tangent = normalize( cross( bd3D, tangent ) );
			vec3 bitangent = cross( bd3D, tangent );
			float phi = interleavedGradientNoise( gl_FragCoord.xy ) * PI2;
			shadow = 0.0;
			for ( int i = 0; i < 5; i ++ ) {
				vec2 offset = vogelDiskSample( i, 5, phi );
				vec3 direction = bd3D + ( tangent * offset.x + bitangent * offset.y ) * texelSize;
				vec3 absDirection = abs( direction );
				float dp = depthA + depthB / max( max( absDirection.x, absDirection.y ), absDirection.z );
				shadow += texture( shadowMap, vec4( direction, dp ) );
			}
			shadow *= 0.2;
		}
		return mix( 1.0, shadow, shadowIntensity );
	}
	#elif defined( SHADOWMAP_TYPE_BASIC )
	float getPointShadow( samplerCube shadowMap, vec2 shadowMapSize, float shadowIntensity, float shadowBias, float shadowRadius, vec4 shadowCoord, float shadowCameraNear, float shadowCameraFar ) {
		float shadow = 1.0;
		vec3 lightToPosition = shadowCoord.xyz;
		vec3 absVec = abs( lightToPosition );
		float viewSpaceZ = max( max( absVec.x, absVec.y ), absVec.z );
		if ( viewSpaceZ - shadowCameraFar <= 0.0 && viewSpaceZ - shadowCameraNear >= 0.0 ) {
			float dp = ( shadowCameraFar * ( viewSpaceZ - shadowCameraNear ) ) / ( viewSpaceZ * ( shadowCameraFar - shadowCameraNear ) );
			dp += shadowBias;
			vec3 bd3D = normalize( lightToPosition );
			float depth = textureCube( shadowMap, bd3D ).r;
			#ifdef USE_REVERSED_DEPTH_BUFFER
				depth = 1.0 - depth;
			#endif
			shadow = step( dp, depth );
		}
		return mix( 1.0, shadow, shadowIntensity );
	}
	#endif
	#endif
#endif`,Zy=`#if NUM_SPOT_LIGHT_COORDS > 0
	uniform mat4 spotLightMatrix[ NUM_SPOT_LIGHT_COORDS ];
	varying vec4 vSpotLightCoord[ NUM_SPOT_LIGHT_COORDS ];
#endif
#ifdef USE_SHADOWMAP
	#if NUM_SUN_LIGHT_SHADOWS > 0
		varying vec4 vSunShadowWorldPosition;
		varying vec3 vSunShadowWorldNormal;
	#endif
	#if NUM_DIR_LIGHT_SHADOWS > 0
		uniform mat4 directionalShadowMatrix[ NUM_DIR_LIGHT_SHADOWS ];
		varying vec4 vDirectionalShadowCoord[ NUM_DIR_LIGHT_SHADOWS ];
		struct DirectionalLightShadow {
			float shadowIntensity;
			float shadowBias;
			float shadowNormalBias;
			float shadowRadius;
			vec2 shadowMapSize;
		};
		uniform DirectionalLightShadow directionalLightShadows[ NUM_DIR_LIGHT_SHADOWS ];
	#endif
	#if NUM_SPOT_LIGHT_SHADOWS > 0
		struct SpotLightShadow {
			float shadowIntensity;
			float shadowBias;
			float shadowNormalBias;
			float shadowRadius;
			vec2 shadowMapSize;
		};
		uniform SpotLightShadow spotLightShadows[ NUM_SPOT_LIGHT_SHADOWS ];
	#endif
	#if NUM_POINT_LIGHT_SHADOWS > 0
		uniform mat4 pointShadowMatrix[ NUM_POINT_LIGHT_SHADOWS ];
		varying vec4 vPointShadowCoord[ NUM_POINT_LIGHT_SHADOWS ];
		struct PointLightShadow {
			float shadowIntensity;
			float shadowBias;
			float shadowNormalBias;
			float shadowRadius;
			vec2 shadowMapSize;
			float shadowCameraNear;
			float shadowCameraFar;
		};
		uniform PointLightShadow pointLightShadows[ NUM_POINT_LIGHT_SHADOWS ];
	#endif
#endif`,jy=`#if ( defined( USE_SHADOWMAP ) && ( NUM_DIR_LIGHT_SHADOWS > 0 || NUM_SUN_LIGHT_SHADOWS > 0 || NUM_POINT_LIGHT_SHADOWS > 0 ) ) || ( NUM_SPOT_LIGHT_COORDS > 0 )
	#ifdef HAS_NORMAL
		vec3 shadowWorldNormal = transformNormalByInverseViewMatrix( transformedNormal, viewMatrix );
	#else
		vec3 shadowWorldNormal = vec3( 0.0 );
	#endif
	vec4 shadowWorldPosition;
#endif
#if defined( USE_SHADOWMAP )
	#if NUM_SUN_LIGHT_SHADOWS > 0
		vSunShadowWorldPosition = vec4( worldPosition.xyz, - mvPosition.z );
		vSunShadowWorldNormal = shadowWorldNormal;
	#endif
	#if NUM_DIR_LIGHT_SHADOWS > 0
		#pragma unroll_loop_start
		for ( int i = 0; i < NUM_DIR_LIGHT_SHADOWS; i ++ ) {
			shadowWorldPosition = worldPosition + vec4( shadowWorldNormal * directionalLightShadows[ i ].shadowNormalBias, 0 );
			vDirectionalShadowCoord[ i ] = directionalShadowMatrix[ i ] * shadowWorldPosition;
		}
		#pragma unroll_loop_end
	#endif
	#if NUM_POINT_LIGHT_SHADOWS > 0
		#pragma unroll_loop_start
		for ( int i = 0; i < NUM_POINT_LIGHT_SHADOWS; i ++ ) {
			shadowWorldPosition = worldPosition + vec4( shadowWorldNormal * pointLightShadows[ i ].shadowNormalBias, 0 );
			vPointShadowCoord[ i ] = pointShadowMatrix[ i ] * shadowWorldPosition;
		}
		#pragma unroll_loop_end
	#endif
#endif
#if NUM_SPOT_LIGHT_COORDS > 0
	#pragma unroll_loop_start
	for ( int i = 0; i < NUM_SPOT_LIGHT_COORDS; i ++ ) {
		shadowWorldPosition = worldPosition;
		#if ( defined( USE_SHADOWMAP ) && UNROLLED_LOOP_INDEX < NUM_SPOT_LIGHT_SHADOWS )
			shadowWorldPosition.xyz += shadowWorldNormal * spotLightShadows[ i ].shadowNormalBias;
		#endif
		vSpotLightCoord[ i ] = spotLightMatrix[ i ] * shadowWorldPosition;
	}
	#pragma unroll_loop_end
#endif`,Ky=`float getShadowMask() {
	float shadow = 1.0;
	#ifdef USE_SHADOWMAP
	#if NUM_SUN_LIGHT_SHADOWS > 0
	SunLightShadow sunLight;
	#pragma unroll_loop_start
	for ( int i = 0; i < NUM_SUN_LIGHT_SHADOWS; i ++ ) {
		sunLight = sunLightShadows[ i ];
		shadow *= receiveShadow ? getSunShadow( sunShadowMap[ i ], sunLight, UNROLLED_LOOP_INDEX ) : 1.0;
	}
	#pragma unroll_loop_end
	#endif
	#if NUM_DIR_LIGHT_SHADOWS > 0
	DirectionalLightShadow directionalLight;
	#pragma unroll_loop_start
	for ( int i = 0; i < NUM_DIR_LIGHT_SHADOWS; i ++ ) {
		directionalLight = directionalLightShadows[ i ];
		shadow *= receiveShadow ? getShadow( directionalShadowMap[ i ], directionalLight.shadowMapSize, directionalLight.shadowIntensity, directionalLight.shadowBias, directionalLight.shadowRadius, vDirectionalShadowCoord[ i ] ) : 1.0;
	}
	#pragma unroll_loop_end
	#endif
	#if NUM_SPOT_LIGHT_SHADOWS > 0
	SpotLightShadow spotLight;
	#pragma unroll_loop_start
	for ( int i = 0; i < NUM_SPOT_LIGHT_SHADOWS; i ++ ) {
		spotLight = spotLightShadows[ i ];
		shadow *= receiveShadow ? getShadow( spotShadowMap[ i ], spotLight.shadowMapSize, spotLight.shadowIntensity, spotLight.shadowBias, spotLight.shadowRadius, vSpotLightCoord[ i ] ) : 1.0;
	}
	#pragma unroll_loop_end
	#endif
	#if NUM_POINT_LIGHT_SHADOWS > 0 && ( defined( SHADOWMAP_TYPE_PCF ) || defined( SHADOWMAP_TYPE_BASIC ) )
	PointLightShadow pointLight;
	#pragma unroll_loop_start
	for ( int i = 0; i < NUM_POINT_LIGHT_SHADOWS; i ++ ) {
		pointLight = pointLightShadows[ i ];
		shadow *= receiveShadow ? getPointShadow( pointShadowMap[ i ], pointLight.shadowMapSize, pointLight.shadowIntensity, pointLight.shadowBias, pointLight.shadowRadius, vPointShadowCoord[ i ], pointLight.shadowCameraNear, pointLight.shadowCameraFar ) : 1.0;
	}
	#pragma unroll_loop_end
	#endif
	#endif
	return shadow;
}`,$y=`#ifdef USE_SKINNING
	mat4 boneMatX = getBoneMatrix( skinIndex.x );
	mat4 boneMatY = getBoneMatrix( skinIndex.y );
	mat4 boneMatZ = getBoneMatrix( skinIndex.z );
	mat4 boneMatW = getBoneMatrix( skinIndex.w );
#endif`,Jy=`#ifdef USE_SKINNING
	uniform mat4 bindMatrix;
	uniform mat4 bindMatrixInverse;
	uniform highp sampler2D boneTexture;
	mat4 getBoneMatrix( const in float i ) {
		int size = textureSize( boneTexture, 0 ).x;
		int j = int( i ) * 4;
		int x = j % size;
		int y = j / size;
		vec4 v1 = texelFetch( boneTexture, ivec2( x, y ), 0 );
		vec4 v2 = texelFetch( boneTexture, ivec2( x + 1, y ), 0 );
		vec4 v3 = texelFetch( boneTexture, ivec2( x + 2, y ), 0 );
		vec4 v4 = texelFetch( boneTexture, ivec2( x + 3, y ), 0 );
		return mat4( v1, v2, v3, v4 );
	}
#endif`,Qy=`#ifdef USE_SKINNING
	vec4 skinVertex = bindMatrix * vec4( transformed, 1.0 );
	vec4 skinned = vec4( 0.0 );
	skinned += boneMatX * skinVertex * skinWeight.x;
	skinned += boneMatY * skinVertex * skinWeight.y;
	skinned += boneMatZ * skinVertex * skinWeight.z;
	skinned += boneMatW * skinVertex * skinWeight.w;
	transformed = ( bindMatrixInverse * skinned ).xyz;
#endif`,ex=`#ifdef USE_SKINNING
	mat4 skinMatrix = mat4( 0.0 );
	skinMatrix += skinWeight.x * boneMatX;
	skinMatrix += skinWeight.y * boneMatY;
	skinMatrix += skinWeight.z * boneMatZ;
	skinMatrix += skinWeight.w * boneMatW;
	skinMatrix = bindMatrixInverse * skinMatrix * bindMatrix;
	objectNormal = vec4( skinMatrix * vec4( objectNormal, 0.0 ) ).xyz;
	#ifdef USE_TANGENT
		objectTangent = vec4( skinMatrix * vec4( objectTangent, 0.0 ) ).xyz;
	#endif
#endif`,tx=`float specularStrength;
#ifdef USE_SPECULARMAP
	vec4 texelSpecular = texture2D( specularMap, vSpecularMapUv );
	specularStrength = texelSpecular.r;
#else
	specularStrength = 1.0;
#endif`,ix=`#ifdef USE_SPECULARMAP
	uniform sampler2D specularMap;
#endif`,nx=`#if defined( TONE_MAPPING )
	gl_FragColor.rgb = toneMapping( gl_FragColor.rgb );
#endif`,sx=`#ifndef saturate
#define saturate( a ) clamp( a, 0.0, 1.0 )
#endif
uniform float toneMappingExposure;
vec3 LinearToneMapping( vec3 color ) {
	return saturate( toneMappingExposure * color );
}
vec3 ReinhardToneMapping( vec3 color ) {
	color *= toneMappingExposure;
	return saturate( color / ( vec3( 1.0 ) + color ) );
}
vec3 CineonToneMapping( vec3 color ) {
	color *= toneMappingExposure;
	color = max( vec3( 0.0 ), color - 0.004 );
	return pow( ( color * ( 6.2 * color + 0.5 ) ) / ( color * ( 6.2 * color + 1.7 ) + 0.06 ), vec3( 2.2 ) );
}
vec3 RRTAndODTFit( vec3 v ) {
	vec3 a = v * ( v + 0.0245786 ) - 0.000090537;
	vec3 b = v * ( 0.983729 * v + 0.4329510 ) + 0.238081;
	return a / b;
}
vec3 ACESFilmicToneMapping( vec3 color ) {
	const mat3 ACESInputMat = mat3(
		vec3( 0.59719, 0.07600, 0.02840 ),		vec3( 0.35458, 0.90834, 0.13383 ),
		vec3( 0.04823, 0.01566, 0.83777 )
	);
	const mat3 ACESOutputMat = mat3(
		vec3(  1.60475, -0.10208, -0.00327 ),		vec3( -0.53108,  1.10813, -0.07276 ),
		vec3( -0.07367, -0.00605,  1.07602 )
	);
	color *= toneMappingExposure / 0.6;
	color = ACESInputMat * color;
	color = RRTAndODTFit( color );
	color = ACESOutputMat * color;
	return saturate( color );
}
const mat3 LINEAR_REC2020_TO_LINEAR_SRGB = mat3(
	vec3( 1.6605, - 0.1246, - 0.0182 ),
	vec3( - 0.5876, 1.1329, - 0.1006 ),
	vec3( - 0.0728, - 0.0083, 1.1187 )
);
const mat3 LINEAR_SRGB_TO_LINEAR_REC2020 = mat3(
	vec3( 0.6274, 0.0691, 0.0164 ),
	vec3( 0.3293, 0.9195, 0.0880 ),
	vec3( 0.0433, 0.0113, 0.8956 )
);
vec3 agxDefaultContrastApprox( vec3 x ) {
	vec3 x2 = x * x;
	vec3 x4 = x2 * x2;
	return + 15.5 * x4 * x2
		- 40.14 * x4 * x
		+ 31.96 * x4
		- 6.868 * x2 * x
		+ 0.4298 * x2
		+ 0.1191 * x
		- 0.00232;
}
vec3 AgXToneMapping( vec3 color ) {
	const mat3 AgXInsetMatrix = mat3(
		vec3( 0.856627153315983, 0.137318972929847, 0.11189821299995 ),
		vec3( 0.0951212405381588, 0.761241990602591, 0.0767994186031903 ),
		vec3( 0.0482516061458583, 0.101439036467562, 0.811302368396859 )
	);
	const mat3 AgXOutsetMatrix = mat3(
		vec3( 1.1271005818144368, - 0.1413297634984383, - 0.14132976349843826 ),
		vec3( - 0.11060664309660323, 1.157823702216272, - 0.11060664309660294 ),
		vec3( - 0.016493938717834573, - 0.016493938717834257, 1.2519364065950405 )
	);
	const float AgxMinEv = - 12.47393;	const float AgxMaxEv = 4.026069;
	color *= toneMappingExposure;
	color = LINEAR_SRGB_TO_LINEAR_REC2020 * color;
	color = AgXInsetMatrix * color;
	color = max( color, 1e-10 );	color = log2( color );
	color = ( color - AgxMinEv ) / ( AgxMaxEv - AgxMinEv );
	color = clamp( color, 0.0, 1.0 );
	color = agxDefaultContrastApprox( color );
	color = AgXOutsetMatrix * color;
	color = pow( max( vec3( 0.0 ), color ), vec3( 2.2 ) );
	color = LINEAR_REC2020_TO_LINEAR_SRGB * color;
	color = clamp( color, 0.0, 1.0 );
	return color;
}
vec3 NeutralToneMapping( vec3 color ) {
	const float StartCompression = 0.8 - 0.04;
	const float Desaturation = 0.15;
	color *= toneMappingExposure;
	float x = min( color.r, min( color.g, color.b ) );
	float offset = x < 0.08 ? x - 6.25 * x * x : 0.04;
	color -= offset;
	float peak = max( color.r, max( color.g, color.b ) );
	if ( peak < StartCompression ) return color;
	float d = 1. - StartCompression;
	float newPeak = 1. - d * d / ( peak + d - StartCompression );
	color *= newPeak / peak;
	float g = 1. - 1. / ( Desaturation * ( peak - newPeak ) + 1. );
	return mix( color, vec3( newPeak ), g );
}
vec3 CustomToneMapping( vec3 color ) { return color; }`,rx=`#ifdef USE_TRANSMISSION
	material.transmission = transmission;
	material.transmissionAlpha = 1.0;
	material.thickness = thickness;
	material.attenuationDistance = attenuationDistance;
	material.attenuationColor = attenuationColor;
	#ifdef USE_TRANSMISSIONMAP
		material.transmission *= texture2D( transmissionMap, vTransmissionMapUv ).r;
	#endif
	#ifdef USE_THICKNESSMAP
		material.thickness *= texture2D( thicknessMap, vThicknessMapUv ).g;
	#endif
	vec3 pos = vWorldPosition;
	vec3 v = normalize( cameraPosition - pos );
	vec3 n = transformNormalByInverseViewMatrix( normal, viewMatrix );
	vec4 transmitted = getIBLVolumeRefraction(
		n, v, material.roughness, material.diffuseContribution, material.specularColorBlended, material.specularF90,
		pos, modelMatrix, viewMatrix, projectionMatrix, material.dispersion, material.ior, material.thickness,
		material.attenuationColor, material.attenuationDistance );
	material.transmissionAlpha = mix( material.transmissionAlpha, transmitted.a, material.transmission );
	totalDiffuse = mix( totalDiffuse, transmitted.rgb, material.transmission );
#endif`,ox=`#ifdef USE_TRANSMISSION
	uniform float transmission;
	uniform float thickness;
	uniform float attenuationDistance;
	uniform vec3 attenuationColor;
	#ifdef USE_TRANSMISSIONMAP
		uniform sampler2D transmissionMap;
	#endif
	#ifdef USE_THICKNESSMAP
		uniform sampler2D thicknessMap;
	#endif
	uniform vec2 transmissionSamplerSize;
	uniform sampler2D transmissionSamplerMap;
	uniform mat4 modelMatrix;
	uniform mat4 projectionMatrix;
	varying vec3 vWorldPosition;
	float w0( float a ) {
		return ( 1.0 / 6.0 ) * ( a * ( a * ( - a + 3.0 ) - 3.0 ) + 1.0 );
	}
	float w1( float a ) {
		return ( 1.0 / 6.0 ) * ( a *  a * ( 3.0 * a - 6.0 ) + 4.0 );
	}
	float w2( float a ){
		return ( 1.0 / 6.0 ) * ( a * ( a * ( - 3.0 * a + 3.0 ) + 3.0 ) + 1.0 );
	}
	float w3( float a ) {
		return ( 1.0 / 6.0 ) * ( a * a * a );
	}
	float g0( float a ) {
		return w0( a ) + w1( a );
	}
	float g1( float a ) {
		return w2( a ) + w3( a );
	}
	float h0( float a ) {
		return - 1.0 + w1( a ) / ( w0( a ) + w1( a ) );
	}
	float h1( float a ) {
		return 1.0 + w3( a ) / ( w2( a ) + w3( a ) );
	}
	vec4 bicubic( sampler2D tex, vec2 uv, vec4 texelSize, float lod ) {
		uv = uv * texelSize.zw + 0.5;
		vec2 iuv = floor( uv );
		vec2 fuv = fract( uv );
		float g0x = g0( fuv.x );
		float g1x = g1( fuv.x );
		float h0x = h0( fuv.x );
		float h1x = h1( fuv.x );
		float h0y = h0( fuv.y );
		float h1y = h1( fuv.y );
		vec2 p0 = ( vec2( iuv.x + h0x, iuv.y + h0y ) - 0.5 ) * texelSize.xy;
		vec2 p1 = ( vec2( iuv.x + h1x, iuv.y + h0y ) - 0.5 ) * texelSize.xy;
		vec2 p2 = ( vec2( iuv.x + h0x, iuv.y + h1y ) - 0.5 ) * texelSize.xy;
		vec2 p3 = ( vec2( iuv.x + h1x, iuv.y + h1y ) - 0.5 ) * texelSize.xy;
		return g0( fuv.y ) * ( g0x * textureLod( tex, p0, lod ) + g1x * textureLod( tex, p1, lod ) ) +
			g1( fuv.y ) * ( g0x * textureLod( tex, p2, lod ) + g1x * textureLod( tex, p3, lod ) );
	}
	vec4 textureBicubic( sampler2D sampler, vec2 uv, float lod ) {
		vec2 fLodSize = vec2( textureSize( sampler, int( lod ) ) );
		vec2 cLodSize = vec2( textureSize( sampler, int( lod + 1.0 ) ) );
		vec2 fLodSizeInv = 1.0 / fLodSize;
		vec2 cLodSizeInv = 1.0 / cLodSize;
		vec4 fSample = bicubic( sampler, uv, vec4( fLodSizeInv, fLodSize ), floor( lod ) );
		vec4 cSample = bicubic( sampler, uv, vec4( cLodSizeInv, cLodSize ), ceil( lod ) );
		return mix( fSample, cSample, fract( lod ) );
	}
	vec3 getVolumeTransmissionRay( const in vec3 n, const in vec3 v, const in float thickness, const in float ior, const in mat4 modelMatrix ) {
		vec3 refractionVector = refract( - v, normalize( n ), 1.0 / ior );
		vec3 modelScale;
		modelScale.x = length( vec3( modelMatrix[ 0 ].xyz ) );
		modelScale.y = length( vec3( modelMatrix[ 1 ].xyz ) );
		modelScale.z = length( vec3( modelMatrix[ 2 ].xyz ) );
		return normalize( refractionVector ) * thickness * modelScale;
	}
	float applyIorToRoughness( const in float roughness, const in float ior ) {
		return roughness * clamp( ior * 2.0 - 2.0, 0.0, 1.0 );
	}
	vec4 getTransmissionSample( const in vec2 fragCoord, const in float roughness, const in float ior ) {
		float lod = log2( transmissionSamplerSize.x ) * applyIorToRoughness( roughness, ior );
		return textureBicubic( transmissionSamplerMap, fragCoord.xy, lod );
	}
	vec3 volumeAttenuation( const in float transmissionDistance, const in vec3 attenuationColor, const in float attenuationDistance ) {
		if ( isinf( attenuationDistance ) ) {
			return vec3( 1.0 );
		} else {
			vec3 attenuationCoefficient = -log( attenuationColor ) / attenuationDistance;
			vec3 transmittance = exp( - attenuationCoefficient * transmissionDistance );			return transmittance;
		}
	}
	vec4 getIBLVolumeRefraction( const in vec3 n, const in vec3 v, const in float roughness, const in vec3 diffuseColor,
		const in vec3 specularColor, const in float specularF90, const in vec3 position, const in mat4 modelMatrix,
		const in mat4 viewMatrix, const in mat4 projMatrix, const in float dispersion, const in float ior, const in float thickness,
		const in vec3 attenuationColor, const in float attenuationDistance ) {
		vec4 transmittedLight;
		vec3 transmittance;
		#ifdef USE_DISPERSION
			float halfSpread = ( ior - 1.0 ) * 0.025 * dispersion;
			vec3 iors = vec3( ior - halfSpread, ior, ior + halfSpread );
			for ( int i = 0; i < 3; i ++ ) {
				vec3 transmissionRay = getVolumeTransmissionRay( n, v, thickness, iors[ i ], modelMatrix );
				vec3 refractedRayExit = position + transmissionRay;
				vec4 ndcPos = projMatrix * viewMatrix * vec4( refractedRayExit, 1.0 );
				vec2 refractionCoords = ndcPos.xy / ndcPos.w;
				refractionCoords += 1.0;
				refractionCoords /= 2.0;
				vec4 transmissionSample = getTransmissionSample( refractionCoords, roughness, iors[ i ] );
				transmittedLight[ i ] = transmissionSample[ i ];
				transmittedLight.a += transmissionSample.a;
				transmittance[ i ] = diffuseColor[ i ] * volumeAttenuation( length( transmissionRay ), attenuationColor, attenuationDistance )[ i ];
			}
			transmittedLight.a /= 3.0;
		#else
			vec3 transmissionRay = getVolumeTransmissionRay( n, v, thickness, ior, modelMatrix );
			vec3 refractedRayExit = position + transmissionRay;
			vec4 ndcPos = projMatrix * viewMatrix * vec4( refractedRayExit, 1.0 );
			vec2 refractionCoords = ndcPos.xy / ndcPos.w;
			refractionCoords += 1.0;
			refractionCoords /= 2.0;
			transmittedLight = getTransmissionSample( refractionCoords, roughness, ior );
			transmittance = diffuseColor * volumeAttenuation( length( transmissionRay ), attenuationColor, attenuationDistance );
		#endif
		vec3 attenuatedColor = transmittance * transmittedLight.rgb;
		vec3 F = EnvironmentBRDF( n, v, specularColor, specularF90, roughness );
		float transmittanceFactor = ( transmittance.r + transmittance.g + transmittance.b ) / 3.0;
		return vec4( ( 1.0 - F ) * attenuatedColor, 1.0 - ( 1.0 - transmittedLight.a ) * transmittanceFactor );
	}
#endif`,ax=`#if defined( USE_UV ) || defined( USE_ANISOTROPY )
	varying vec2 vUv;
#endif
#ifdef USE_MAP
	varying vec2 vMapUv;
#endif
#ifdef USE_ALPHAMAP
	varying vec2 vAlphaMapUv;
#endif
#ifdef USE_LIGHTMAP
	varying vec2 vLightMapUv;
#endif
#ifdef USE_AOMAP
	varying vec2 vAoMapUv;
#endif
#ifdef USE_BUMPMAP
	varying vec2 vBumpMapUv;
#endif
#ifdef USE_NORMALMAP
	varying vec2 vNormalMapUv;
#endif
#ifdef USE_EMISSIVEMAP
	varying vec2 vEmissiveMapUv;
#endif
#ifdef USE_METALNESSMAP
	varying vec2 vMetalnessMapUv;
#endif
#ifdef USE_ROUGHNESSMAP
	varying vec2 vRoughnessMapUv;
#endif
#ifdef USE_DIFFUSE_ROUGHNESSMAP
	varying vec2 vDiffuseRoughnessMapUv;
#endif
#ifdef USE_ANISOTROPYMAP
	varying vec2 vAnisotropyMapUv;
#endif
#ifdef USE_CLEARCOATMAP
	varying vec2 vClearcoatMapUv;
#endif
#ifdef USE_CLEARCOAT_NORMALMAP
	varying vec2 vClearcoatNormalMapUv;
#endif
#ifdef USE_CLEARCOAT_ROUGHNESSMAP
	varying vec2 vClearcoatRoughnessMapUv;
#endif
#ifdef USE_IRIDESCENCEMAP
	varying vec2 vIridescenceMapUv;
#endif
#ifdef USE_IRIDESCENCE_THICKNESSMAP
	varying vec2 vIridescenceThicknessMapUv;
#endif
#ifdef USE_SHEEN_COLORMAP
	varying vec2 vSheenColorMapUv;
#endif
#ifdef USE_SHEEN_ROUGHNESSMAP
	varying vec2 vSheenRoughnessMapUv;
#endif
#ifdef USE_SPECULARMAP
	varying vec2 vSpecularMapUv;
#endif
#ifdef USE_SPECULAR_COLORMAP
	varying vec2 vSpecularColorMapUv;
#endif
#ifdef USE_SPECULAR_INTENSITYMAP
	varying vec2 vSpecularIntensityMapUv;
#endif
#ifdef USE_TRANSMISSIONMAP
	uniform mat3 transmissionMapTransform;
	varying vec2 vTransmissionMapUv;
#endif
#ifdef USE_THICKNESSMAP
	uniform mat3 thicknessMapTransform;
	varying vec2 vThicknessMapUv;
#endif`,lx=`#if defined( USE_UV ) || defined( USE_ANISOTROPY )
	varying vec2 vUv;
#endif
#ifdef USE_MAP
	uniform mat3 mapTransform;
	varying vec2 vMapUv;
#endif
#ifdef USE_ALPHAMAP
	uniform mat3 alphaMapTransform;
	varying vec2 vAlphaMapUv;
#endif
#ifdef USE_LIGHTMAP
	uniform mat3 lightMapTransform;
	varying vec2 vLightMapUv;
#endif
#ifdef USE_AOMAP
	uniform mat3 aoMapTransform;
	varying vec2 vAoMapUv;
#endif
#ifdef USE_BUMPMAP
	uniform mat3 bumpMapTransform;
	varying vec2 vBumpMapUv;
#endif
#ifdef USE_NORMALMAP
	uniform mat3 normalMapTransform;
	varying vec2 vNormalMapUv;
#endif
#ifdef USE_DISPLACEMENTMAP
	uniform mat3 displacementMapTransform;
	varying vec2 vDisplacementMapUv;
#endif
#ifdef USE_EMISSIVEMAP
	uniform mat3 emissiveMapTransform;
	varying vec2 vEmissiveMapUv;
#endif
#ifdef USE_METALNESSMAP
	uniform mat3 metalnessMapTransform;
	varying vec2 vMetalnessMapUv;
#endif
#ifdef USE_ROUGHNESSMAP
	uniform mat3 roughnessMapTransform;
	varying vec2 vRoughnessMapUv;
#endif
#ifdef USE_DIFFUSE_ROUGHNESSMAP
	uniform mat3 diffuseRoughnessMapTransform;
	varying vec2 vDiffuseRoughnessMapUv;
#endif
#ifdef USE_ANISOTROPYMAP
	uniform mat3 anisotropyMapTransform;
	varying vec2 vAnisotropyMapUv;
#endif
#ifdef USE_CLEARCOATMAP
	uniform mat3 clearcoatMapTransform;
	varying vec2 vClearcoatMapUv;
#endif
#ifdef USE_CLEARCOAT_NORMALMAP
	uniform mat3 clearcoatNormalMapTransform;
	varying vec2 vClearcoatNormalMapUv;
#endif
#ifdef USE_CLEARCOAT_ROUGHNESSMAP
	uniform mat3 clearcoatRoughnessMapTransform;
	varying vec2 vClearcoatRoughnessMapUv;
#endif
#ifdef USE_SHEEN_COLORMAP
	uniform mat3 sheenColorMapTransform;
	varying vec2 vSheenColorMapUv;
#endif
#ifdef USE_SHEEN_ROUGHNESSMAP
	uniform mat3 sheenRoughnessMapTransform;
	varying vec2 vSheenRoughnessMapUv;
#endif
#ifdef USE_IRIDESCENCEMAP
	uniform mat3 iridescenceMapTransform;
	varying vec2 vIridescenceMapUv;
#endif
#ifdef USE_IRIDESCENCE_THICKNESSMAP
	uniform mat3 iridescenceThicknessMapTransform;
	varying vec2 vIridescenceThicknessMapUv;
#endif
#ifdef USE_SPECULARMAP
	uniform mat3 specularMapTransform;
	varying vec2 vSpecularMapUv;
#endif
#ifdef USE_SPECULAR_COLORMAP
	uniform mat3 specularColorMapTransform;
	varying vec2 vSpecularColorMapUv;
#endif
#ifdef USE_SPECULAR_INTENSITYMAP
	uniform mat3 specularIntensityMapTransform;
	varying vec2 vSpecularIntensityMapUv;
#endif
#ifdef USE_TRANSMISSIONMAP
	uniform mat3 transmissionMapTransform;
	varying vec2 vTransmissionMapUv;
#endif
#ifdef USE_THICKNESSMAP
	uniform mat3 thicknessMapTransform;
	varying vec2 vThicknessMapUv;
#endif`,cx=`#if defined( USE_UV ) || defined( USE_ANISOTROPY )
	vUv = vec3( uv, 1 ).xy;
#endif
#ifdef USE_MAP
	vMapUv = ( mapTransform * vec3( MAP_UV, 1 ) ).xy;
#endif
#ifdef USE_ALPHAMAP
	vAlphaMapUv = ( alphaMapTransform * vec3( ALPHAMAP_UV, 1 ) ).xy;
#endif
#ifdef USE_LIGHTMAP
	vLightMapUv = ( lightMapTransform * vec3( LIGHTMAP_UV, 1 ) ).xy;
#endif
#ifdef USE_AOMAP
	vAoMapUv = ( aoMapTransform * vec3( AOMAP_UV, 1 ) ).xy;
#endif
#ifdef USE_BUMPMAP
	vBumpMapUv = ( bumpMapTransform * vec3( BUMPMAP_UV, 1 ) ).xy;
#endif
#ifdef USE_NORMALMAP
	vNormalMapUv = ( normalMapTransform * vec3( NORMALMAP_UV, 1 ) ).xy;
#endif
#ifdef USE_DISPLACEMENTMAP
	vDisplacementMapUv = ( displacementMapTransform * vec3( DISPLACEMENTMAP_UV, 1 ) ).xy;
#endif
#ifdef USE_EMISSIVEMAP
	vEmissiveMapUv = ( emissiveMapTransform * vec3( EMISSIVEMAP_UV, 1 ) ).xy;
#endif
#ifdef USE_METALNESSMAP
	vMetalnessMapUv = ( metalnessMapTransform * vec3( METALNESSMAP_UV, 1 ) ).xy;
#endif
#ifdef USE_ROUGHNESSMAP
	vRoughnessMapUv = ( roughnessMapTransform * vec3( ROUGHNESSMAP_UV, 1 ) ).xy;
#endif
#ifdef USE_DIFFUSE_ROUGHNESSMAP
	vDiffuseRoughnessMapUv = ( diffuseRoughnessMapTransform * vec3( DIFFUSE_ROUGHNESSMAP_UV, 1 ) ).xy;
#endif
#ifdef USE_ANISOTROPYMAP
	vAnisotropyMapUv = ( anisotropyMapTransform * vec3( ANISOTROPYMAP_UV, 1 ) ).xy;
#endif
#ifdef USE_CLEARCOATMAP
	vClearcoatMapUv = ( clearcoatMapTransform * vec3( CLEARCOATMAP_UV, 1 ) ).xy;
#endif
#ifdef USE_CLEARCOAT_NORMALMAP
	vClearcoatNormalMapUv = ( clearcoatNormalMapTransform * vec3( CLEARCOAT_NORMALMAP_UV, 1 ) ).xy;
#endif
#ifdef USE_CLEARCOAT_ROUGHNESSMAP
	vClearcoatRoughnessMapUv = ( clearcoatRoughnessMapTransform * vec3( CLEARCOAT_ROUGHNESSMAP_UV, 1 ) ).xy;
#endif
#ifdef USE_IRIDESCENCEMAP
	vIridescenceMapUv = ( iridescenceMapTransform * vec3( IRIDESCENCEMAP_UV, 1 ) ).xy;
#endif
#ifdef USE_IRIDESCENCE_THICKNESSMAP
	vIridescenceThicknessMapUv = ( iridescenceThicknessMapTransform * vec3( IRIDESCENCE_THICKNESSMAP_UV, 1 ) ).xy;
#endif
#ifdef USE_SHEEN_COLORMAP
	vSheenColorMapUv = ( sheenColorMapTransform * vec3( SHEEN_COLORMAP_UV, 1 ) ).xy;
#endif
#ifdef USE_SHEEN_ROUGHNESSMAP
	vSheenRoughnessMapUv = ( sheenRoughnessMapTransform * vec3( SHEEN_ROUGHNESSMAP_UV, 1 ) ).xy;
#endif
#ifdef USE_SPECULARMAP
	vSpecularMapUv = ( specularMapTransform * vec3( SPECULARMAP_UV, 1 ) ).xy;
#endif
#ifdef USE_SPECULAR_COLORMAP
	vSpecularColorMapUv = ( specularColorMapTransform * vec3( SPECULAR_COLORMAP_UV, 1 ) ).xy;
#endif
#ifdef USE_SPECULAR_INTENSITYMAP
	vSpecularIntensityMapUv = ( specularIntensityMapTransform * vec3( SPECULAR_INTENSITYMAP_UV, 1 ) ).xy;
#endif
#ifdef USE_TRANSMISSIONMAP
	vTransmissionMapUv = ( transmissionMapTransform * vec3( TRANSMISSIONMAP_UV, 1 ) ).xy;
#endif
#ifdef USE_THICKNESSMAP
	vThicknessMapUv = ( thicknessMapTransform * vec3( THICKNESSMAP_UV, 1 ) ).xy;
#endif`,hx=`#if defined( USE_ENVMAP ) || defined( DISTANCE ) || defined ( USE_SHADOWMAP ) || defined ( USE_TRANSMISSION ) || NUM_SPOT_LIGHT_COORDS > 0
	vec4 worldPosition = vec4( transformed, 1.0 );
	#ifdef USE_BATCHING
		worldPosition = batchingMatrix * worldPosition;
	#endif
	#ifdef USE_INSTANCING
		worldPosition = instanceMatrix * worldPosition;
	#endif
	worldPosition = modelMatrix * worldPosition;
#endif`,ux=`varying vec2 vUv;
uniform mat3 uvTransform;
void main() {
	vUv = ( uvTransform * vec3( uv, 1 ) ).xy;
	gl_Position = vec4( position.xy, 1.0, 1.0 );
}`,dx=`uniform sampler2D t2D;
uniform float backgroundIntensity;
varying vec2 vUv;
void main() {
	vec4 texColor = texture2D( t2D, vUv );
	#ifdef DECODE_VIDEO_TEXTURE
		texColor = vec4( mix( pow( texColor.rgb * 0.9478672986 + vec3( 0.0521327014 ), vec3( 2.4 ) ), texColor.rgb * 0.0773993808, vec3( lessThanEqual( texColor.rgb, vec3( 0.04045 ) ) ) ), texColor.w );
	#endif
	texColor.rgb *= backgroundIntensity;
	gl_FragColor = texColor;
	#include <tonemapping_fragment>
	#include <colorspace_fragment>
}`,fx=`varying vec3 vWorldDirection;
#include <common>
void main() {
	vWorldDirection = transformDirection( position, modelMatrix );
	#include <begin_vertex>
	#include <project_vertex>
	gl_Position.z = gl_Position.w;
}`,px=`uniform float backgroundBlurriness;
uniform float backgroundIntensity;
uniform mat3 backgroundRotation;
varying vec3 vWorldDirection;
#include <envmap_common_pars_fragment>
void main() {
	#ifdef ENVMAP_TYPE_PMREM
		vec4 texColor = textureLod( envMap, backgroundRotation * vWorldDirection, roughnessToMip( backgroundBlurriness ) );
	#else
		vec4 texColor = textureCube( envMap, backgroundRotation * vWorldDirection );
	#endif
	texColor.rgb *= backgroundIntensity;
	gl_FragColor = texColor;
	#include <tonemapping_fragment>
	#include <colorspace_fragment>
}`,mx=`varying vec3 vWorldDirection;
#include <common>
void main() {
	vWorldDirection = transformDirection( position, modelMatrix );
	#include <begin_vertex>
	#include <project_vertex>
	gl_Position.z = gl_Position.w;
}`,gx=`uniform samplerCube tCube;
uniform float tFlip;
uniform float opacity;
varying vec3 vWorldDirection;
void main() {
	vec4 texColor = textureCube( tCube, vec3( tFlip * vWorldDirection.x, vWorldDirection.yz ) );
	gl_FragColor = texColor;
	gl_FragColor.a *= opacity;
	#include <tonemapping_fragment>
	#include <colorspace_fragment>
}`,vx=`#include <common>
#include <batching_pars_vertex>
#include <uv_pars_vertex>
#include <displacementmap_pars_vertex>
#include <morphtarget_pars_vertex>
#include <skinning_pars_vertex>
#include <logdepthbuf_pars_vertex>
#include <clipping_planes_pars_vertex>
varying vec2 vHighPrecisionZW;
void main() {
	#include <uv_vertex>
	#include <batching_vertex>
	#include <skinbase_vertex>
	#include <morphinstance_vertex>
	#ifdef USE_DISPLACEMENTMAP
		#include <beginnormal_vertex>
		#include <morphnormal_vertex>
		#include <skinnormal_vertex>
	#endif
	#include <begin_vertex>
	#include <morphtarget_vertex>
	#include <skinning_vertex>
	#include <displacementmap_vertex>
	#include <project_vertex>
	#include <logdepthbuf_vertex>
	#include <clipping_planes_vertex>
	vHighPrecisionZW = gl_Position.zw;
}`,yx=`#if DEPTH_PACKING == 3200
	uniform float opacity;
#endif
#include <common>
#include <packing>
#include <uv_pars_fragment>
#include <map_pars_fragment>
#include <alphamap_pars_fragment>
#include <alphatest_pars_fragment>
#include <alphahash_pars_fragment>
#include <logdepthbuf_pars_fragment>
#include <clipping_planes_pars_fragment>
varying vec2 vHighPrecisionZW;
void main() {
	vec4 diffuseColor = vec4( 1.0 );
	#include <clipping_planes_fragment>
	#if DEPTH_PACKING == 3200
		diffuseColor.a = opacity;
	#endif
	#include <map_fragment>
	#include <alphamap_fragment>
	#include <alphatest_fragment>
	#include <alphahash_fragment>
	#include <logdepthbuf_fragment>
	#ifdef USE_REVERSED_DEPTH_BUFFER
		float fragCoordZ = vHighPrecisionZW[ 0 ] / vHighPrecisionZW[ 1 ];
	#else
		float fragCoordZ = 0.5 * vHighPrecisionZW[ 0 ] / vHighPrecisionZW[ 1 ] + 0.5;
	#endif
	#if DEPTH_PACKING == 3200
		gl_FragColor = vec4( vec3( 1.0 - fragCoordZ ), opacity );
	#elif DEPTH_PACKING == 3201
		gl_FragColor = packDepthToRGBA( fragCoordZ );
	#elif DEPTH_PACKING == 3202
		gl_FragColor = vec4( packDepthToRGB( fragCoordZ ), 1.0 );
	#elif DEPTH_PACKING == 3203
		gl_FragColor = vec4( packDepthToRG( fragCoordZ ), 0.0, 1.0 );
	#endif
}`,xx=`#define DISTANCE
varying vec3 vWorldPosition;
#include <common>
#include <batching_pars_vertex>
#include <uv_pars_vertex>
#include <displacementmap_pars_vertex>
#include <morphtarget_pars_vertex>
#include <skinning_pars_vertex>
#include <clipping_planes_pars_vertex>
void main() {
	#include <uv_vertex>
	#include <batching_vertex>
	#include <skinbase_vertex>
	#include <morphinstance_vertex>
	#ifdef USE_DISPLACEMENTMAP
		#include <beginnormal_vertex>
		#include <morphnormal_vertex>
		#include <skinnormal_vertex>
	#endif
	#include <begin_vertex>
	#include <morphtarget_vertex>
	#include <skinning_vertex>
	#include <displacementmap_vertex>
	#include <project_vertex>
	#include <worldpos_vertex>
	#include <clipping_planes_vertex>
	vWorldPosition = worldPosition.xyz;
}`,_x=`#define DISTANCE
uniform vec3 referencePosition;
uniform float nearDistance;
uniform float farDistance;
varying vec3 vWorldPosition;
#include <common>
#include <uv_pars_fragment>
#include <map_pars_fragment>
#include <alphamap_pars_fragment>
#include <alphatest_pars_fragment>
#include <alphahash_pars_fragment>
#include <clipping_planes_pars_fragment>
void main() {
	vec4 diffuseColor = vec4( 1.0 );
	#include <clipping_planes_fragment>
	#include <map_fragment>
	#include <alphamap_fragment>
	#include <alphatest_fragment>
	#include <alphahash_fragment>
	float dist = length( vWorldPosition - referencePosition );
	dist = ( dist - nearDistance ) / ( farDistance - nearDistance );
	dist = saturate( dist );
	gl_FragColor = vec4( dist, 0.0, 0.0, 1.0 );
}`,bx=`varying vec3 vWorldDirection;
#include <common>
void main() {
	vWorldDirection = transformDirection( position, modelMatrix );
	#include <begin_vertex>
	#include <project_vertex>
}`,Sx=`uniform sampler2D tEquirect;
varying vec3 vWorldDirection;
#include <common>
void main() {
	vec3 direction = normalize( vWorldDirection );
	vec2 sampleUV = equirectUv( direction );
	gl_FragColor = texture2D( tEquirect, sampleUV );
	#include <tonemapping_fragment>
	#include <colorspace_fragment>
}`,Mx=`uniform float scale;
attribute float lineDistance;
varying float vLineDistance;
#include <common>
#include <uv_pars_vertex>
#include <color_pars_vertex>
#include <fog_pars_vertex>
#include <morphtarget_pars_vertex>
#include <logdepthbuf_pars_vertex>
#include <clipping_planes_pars_vertex>
void main() {
	vLineDistance = scale * lineDistance;
	#include <uv_vertex>
	#include <color_vertex>
	#include <morphinstance_vertex>
	#include <morphcolor_vertex>
	#include <begin_vertex>
	#include <morphtarget_vertex>
	#include <project_vertex>
	#include <logdepthbuf_vertex>
	#include <clipping_planes_vertex>
	#include <fog_vertex>
}`,wx=`uniform vec3 diffuse;
uniform float opacity;
uniform float dashSize;
uniform float totalSize;
varying float vLineDistance;
#include <common>
#include <color_pars_fragment>
#include <uv_pars_fragment>
#include <map_pars_fragment>
#include <fog_pars_fragment>
#include <logdepthbuf_pars_fragment>
#include <clipping_planes_pars_fragment>
void main() {
	vec4 diffuseColor = vec4( diffuse, opacity );
	#include <clipping_planes_fragment>
	if ( mod( vLineDistance, totalSize ) > dashSize ) {
		discard;
	}
	vec3 outgoingLight = vec3( 0.0 );
	#include <logdepthbuf_fragment>
	#include <map_fragment>
	#include <color_fragment>
	outgoingLight = diffuseColor.rgb;
	#include <opaque_fragment>
	#include <tonemapping_fragment>
	#include <colorspace_fragment>
	#include <fog_fragment>
	#include <premultiplied_alpha_fragment>
}`,Tx=`#include <common>
#include <batching_pars_vertex>
#include <uv_pars_vertex>
#include <envmap_pars_vertex>
#include <color_pars_vertex>
#include <fog_pars_vertex>
#include <morphtarget_pars_vertex>
#include <skinning_pars_vertex>
#include <logdepthbuf_pars_vertex>
#include <clipping_planes_pars_vertex>
void main() {
	#include <uv_vertex>
	#include <color_vertex>
	#include <morphinstance_vertex>
	#include <morphcolor_vertex>
	#include <batching_vertex>
	#if defined ( USE_ENVMAP ) || defined ( USE_SKINNING )
		#include <beginnormal_vertex>
		#include <morphnormal_vertex>
		#include <skinbase_vertex>
		#include <skinnormal_vertex>
		#include <defaultnormal_vertex>
	#endif
	#include <begin_vertex>
	#include <morphtarget_vertex>
	#include <skinning_vertex>
	#include <project_vertex>
	#include <logdepthbuf_vertex>
	#include <clipping_planes_vertex>
	#include <worldpos_vertex>
	#include <envmap_vertex>
	#include <fog_vertex>
}`,Ex=`uniform vec3 diffuse;
uniform float opacity;
#ifndef FLAT_SHADED
	varying vec3 vNormal;
#endif
#include <common>
#include <dithering_pars_fragment>
#include <color_pars_fragment>
#include <uv_pars_fragment>
#include <map_pars_fragment>
#include <alphamap_pars_fragment>
#include <alphatest_pars_fragment>
#include <alphahash_pars_fragment>
#include <aomap_pars_fragment>
#include <lightmap_pars_fragment>
#include <envmap_common_pars_fragment>
#include <envmap_pars_fragment>
#include <fog_pars_fragment>
#include <specularmap_pars_fragment>
#include <logdepthbuf_pars_fragment>
#include <clipping_planes_pars_fragment>
void main() {
	vec4 diffuseColor = vec4( diffuse, opacity );
	#include <clipping_planes_fragment>
	#include <logdepthbuf_fragment>
	#include <map_fragment>
	#include <color_fragment>
	#include <alphamap_fragment>
	#include <alphatest_fragment>
	#include <alphahash_fragment>
	#include <specularmap_fragment>
	ReflectedLight reflectedLight = ReflectedLight( vec3( 0.0 ), vec3( 0.0 ), vec3( 0.0 ), vec3( 0.0 ) );
	#ifdef USE_LIGHTMAP
		vec4 lightMapTexel = texture2D( lightMap, vLightMapUv );
		reflectedLight.indirectDiffuse += lightMapTexel.rgb * lightMapIntensity * RECIPROCAL_PI;
	#else
		reflectedLight.indirectDiffuse += vec3( 1.0 );
	#endif
	#include <aomap_fragment>
	reflectedLight.indirectDiffuse *= diffuseColor.rgb;
	vec3 outgoingLight = reflectedLight.indirectDiffuse;
	#include <envmap_fragment>
	#include <opaque_fragment>
	#include <tonemapping_fragment>
	#include <colorspace_fragment>
	#include <fog_fragment>
	#include <premultiplied_alpha_fragment>
	#include <dithering_fragment>
}`,Ax=`#define LAMBERT
varying vec3 vViewPosition;
#include <common>
#include <batching_pars_vertex>
#include <uv_pars_vertex>
#include <displacementmap_pars_vertex>
#include <envmap_pars_vertex>
#include <color_pars_vertex>
#include <fog_pars_vertex>
#include <normal_pars_vertex>
#include <morphtarget_pars_vertex>
#include <skinning_pars_vertex>
#include <shadowmap_pars_vertex>
#include <logdepthbuf_pars_vertex>
#include <clipping_planes_pars_vertex>
void main() {
	#include <uv_vertex>
	#include <color_vertex>
	#include <morphinstance_vertex>
	#include <morphcolor_vertex>
	#include <batching_vertex>
	#include <beginnormal_vertex>
	#include <morphnormal_vertex>
	#include <skinbase_vertex>
	#include <skinnormal_vertex>
	#include <defaultnormal_vertex>
	#include <normal_vertex>
	#include <begin_vertex>
	#include <morphtarget_vertex>
	#include <skinning_vertex>
	#include <displacementmap_vertex>
	#include <project_vertex>
	#include <logdepthbuf_vertex>
	#include <clipping_planes_vertex>
	vViewPosition = - mvPosition.xyz;
	#include <worldpos_vertex>
	#include <envmap_vertex>
	#include <shadowmap_vertex>
	#include <fog_vertex>
}`,Rx=`#define LAMBERT
uniform vec3 diffuse;
uniform vec3 emissive;
uniform float opacity;
#include <common>
#include <dithering_pars_fragment>
#include <color_pars_fragment>
#include <uv_pars_fragment>
#include <map_pars_fragment>
#include <alphamap_pars_fragment>
#include <alphatest_pars_fragment>
#include <alphahash_pars_fragment>
#include <aomap_pars_fragment>
#include <lightmap_pars_fragment>
#include <emissivemap_pars_fragment>
#include <envmap_common_pars_fragment>
#include <envmap_pars_fragment>
#include <envmap_physical_pars_fragment>
#include <fog_pars_fragment>
#include <bsdfs>
#include <lights_pars_begin>
#include <normal_pars_fragment>
#include <lights_lambert_pars_fragment>
#include <shadowmap_pars_fragment>
#include <bumpmap_pars_fragment>
#include <normalmap_pars_fragment>
#include <specularmap_pars_fragment>
#include <logdepthbuf_pars_fragment>
#include <clipping_planes_pars_fragment>
void main() {
	vec4 diffuseColor = vec4( diffuse, opacity );
	#include <clipping_planes_fragment>
	ReflectedLight reflectedLight = ReflectedLight( vec3( 0.0 ), vec3( 0.0 ), vec3( 0.0 ), vec3( 0.0 ) );
	vec3 totalEmissiveRadiance = emissive;
	#include <logdepthbuf_fragment>
	#include <map_fragment>
	#include <color_fragment>
	#include <alphamap_fragment>
	#include <alphatest_fragment>
	#include <alphahash_fragment>
	#include <specularmap_fragment>
	#include <normal_fragment_begin>
	#include <normal_fragment_maps>
	#include <emissivemap_fragment>
	#include <lights_lambert_fragment>
	#include <lights_fragment_begin>
	#include <lights_fragment_maps>
	#include <lights_fragment_end>
	#include <aomap_fragment>
	vec3 outgoingLight = reflectedLight.directDiffuse + reflectedLight.indirectDiffuse + totalEmissiveRadiance;
	#include <envmap_fragment>
	#include <opaque_fragment>
	#include <tonemapping_fragment>
	#include <colorspace_fragment>
	#include <fog_fragment>
	#include <premultiplied_alpha_fragment>
	#include <dithering_fragment>
}`,Cx=`#define MATCAP
varying vec3 vViewPosition;
#include <common>
#include <batching_pars_vertex>
#include <uv_pars_vertex>
#include <color_pars_vertex>
#include <displacementmap_pars_vertex>
#include <fog_pars_vertex>
#include <normal_pars_vertex>
#include <morphtarget_pars_vertex>
#include <skinning_pars_vertex>
#include <logdepthbuf_pars_vertex>
#include <clipping_planes_pars_vertex>
void main() {
	#include <uv_vertex>
	#include <color_vertex>
	#include <morphinstance_vertex>
	#include <morphcolor_vertex>
	#include <batching_vertex>
	#include <beginnormal_vertex>
	#include <morphnormal_vertex>
	#include <skinbase_vertex>
	#include <skinnormal_vertex>
	#include <defaultnormal_vertex>
	#include <normal_vertex>
	#include <begin_vertex>
	#include <morphtarget_vertex>
	#include <skinning_vertex>
	#include <displacementmap_vertex>
	#include <project_vertex>
	#include <logdepthbuf_vertex>
	#include <clipping_planes_vertex>
	#include <fog_vertex>
	vViewPosition = - mvPosition.xyz;
}`,Px=`#define MATCAP
uniform vec3 diffuse;
uniform float opacity;
uniform sampler2D matcap;
varying vec3 vViewPosition;
#include <common>
#include <dithering_pars_fragment>
#include <color_pars_fragment>
#include <uv_pars_fragment>
#include <map_pars_fragment>
#include <alphamap_pars_fragment>
#include <alphatest_pars_fragment>
#include <alphahash_pars_fragment>
#include <fog_pars_fragment>
#include <normal_pars_fragment>
#include <bumpmap_pars_fragment>
#include <normalmap_pars_fragment>
#include <logdepthbuf_pars_fragment>
#include <clipping_planes_pars_fragment>
void main() {
	vec4 diffuseColor = vec4( diffuse, opacity );
	#include <clipping_planes_fragment>
	#include <logdepthbuf_fragment>
	#include <map_fragment>
	#include <color_fragment>
	#include <alphamap_fragment>
	#include <alphatest_fragment>
	#include <alphahash_fragment>
	#include <normal_fragment_begin>
	#include <normal_fragment_maps>
	vec3 viewDir = normalize( vViewPosition );
	vec3 x = normalize( vec3( viewDir.z, 0.0, - viewDir.x ) );
	vec3 y = cross( viewDir, x );
	vec2 uv = vec2( dot( x, normal ), dot( y, normal ) ) * 0.495 + 0.5;
	#ifdef USE_MATCAP
		vec4 matcapColor = texture2D( matcap, uv );
	#else
		vec4 matcapColor = vec4( vec3( mix( 0.2, 0.8, uv.y ) ), 1.0 );
	#endif
	vec3 outgoingLight = diffuseColor.rgb * matcapColor.rgb;
	#include <opaque_fragment>
	#include <tonemapping_fragment>
	#include <colorspace_fragment>
	#include <fog_fragment>
	#include <premultiplied_alpha_fragment>
	#include <dithering_fragment>
}`,Ix=`#define NORMAL
#if defined( FLAT_SHADED ) || defined( USE_BUMPMAP ) || defined( USE_NORMALMAP_TANGENTSPACE )
	varying vec3 vViewPosition;
#endif
#include <common>
#include <batching_pars_vertex>
#include <uv_pars_vertex>
#include <displacementmap_pars_vertex>
#include <normal_pars_vertex>
#include <morphtarget_pars_vertex>
#include <skinning_pars_vertex>
#include <logdepthbuf_pars_vertex>
#include <clipping_planes_pars_vertex>
void main() {
	#include <uv_vertex>
	#include <batching_vertex>
	#include <beginnormal_vertex>
	#include <morphinstance_vertex>
	#include <morphnormal_vertex>
	#include <skinbase_vertex>
	#include <skinnormal_vertex>
	#include <defaultnormal_vertex>
	#include <normal_vertex>
	#include <begin_vertex>
	#include <morphtarget_vertex>
	#include <skinning_vertex>
	#include <displacementmap_vertex>
	#include <project_vertex>
	#include <logdepthbuf_vertex>
	#include <clipping_planes_vertex>
#if defined( FLAT_SHADED ) || defined( USE_BUMPMAP ) || defined( USE_NORMALMAP_TANGENTSPACE )
	vViewPosition = - mvPosition.xyz;
#endif
}`,Dx=`#define NORMAL
uniform float opacity;
#if defined( FLAT_SHADED ) || defined( USE_BUMPMAP ) || defined( USE_NORMALMAP_TANGENTSPACE )
	varying vec3 vViewPosition;
#endif
#include <uv_pars_fragment>
#include <normal_pars_fragment>
#include <bumpmap_pars_fragment>
#include <normalmap_pars_fragment>
#include <logdepthbuf_pars_fragment>
#include <clipping_planes_pars_fragment>
void main() {
	vec4 diffuseColor = vec4( 0.0, 0.0, 0.0, opacity );
	#include <clipping_planes_fragment>
	#include <logdepthbuf_fragment>
	#include <normal_fragment_begin>
	#include <normal_fragment_maps>
	gl_FragColor = vec4( normalize( normal ) * 0.5 + 0.5, diffuseColor.a );
	#ifdef OPAQUE
		gl_FragColor.a = 1.0;
	#endif
}`,Lx=`#define PHONG
varying vec3 vViewPosition;
#include <common>
#include <batching_pars_vertex>
#include <uv_pars_vertex>
#include <displacementmap_pars_vertex>
#include <envmap_pars_vertex>
#include <color_pars_vertex>
#include <fog_pars_vertex>
#include <normal_pars_vertex>
#include <morphtarget_pars_vertex>
#include <skinning_pars_vertex>
#include <shadowmap_pars_vertex>
#include <logdepthbuf_pars_vertex>
#include <clipping_planes_pars_vertex>
void main() {
	#include <uv_vertex>
	#include <color_vertex>
	#include <morphcolor_vertex>
	#include <batching_vertex>
	#include <beginnormal_vertex>
	#include <morphinstance_vertex>
	#include <morphnormal_vertex>
	#include <skinbase_vertex>
	#include <skinnormal_vertex>
	#include <defaultnormal_vertex>
	#include <normal_vertex>
	#include <begin_vertex>
	#include <morphtarget_vertex>
	#include <skinning_vertex>
	#include <displacementmap_vertex>
	#include <project_vertex>
	#include <logdepthbuf_vertex>
	#include <clipping_planes_vertex>
	vViewPosition = - mvPosition.xyz;
	#include <worldpos_vertex>
	#include <envmap_vertex>
	#include <shadowmap_vertex>
	#include <fog_vertex>
}`,Ux=`#define PHONG
uniform vec3 diffuse;
uniform vec3 emissive;
uniform vec3 specular;
uniform float shininess;
uniform float opacity;
#include <common>
#include <dithering_pars_fragment>
#include <color_pars_fragment>
#include <uv_pars_fragment>
#include <map_pars_fragment>
#include <alphamap_pars_fragment>
#include <alphatest_pars_fragment>
#include <alphahash_pars_fragment>
#include <aomap_pars_fragment>
#include <lightmap_pars_fragment>
#include <emissivemap_pars_fragment>
#include <envmap_common_pars_fragment>
#include <envmap_pars_fragment>
#include <envmap_physical_pars_fragment>
#include <fog_pars_fragment>
#include <bsdfs>
#include <lights_pars_begin>
#include <normal_pars_fragment>
#include <lights_phong_pars_fragment>
#include <shadowmap_pars_fragment>
#include <bumpmap_pars_fragment>
#include <normalmap_pars_fragment>
#include <specularmap_pars_fragment>
#include <logdepthbuf_pars_fragment>
#include <clipping_planes_pars_fragment>
void main() {
	vec4 diffuseColor = vec4( diffuse, opacity );
	#include <clipping_planes_fragment>
	ReflectedLight reflectedLight = ReflectedLight( vec3( 0.0 ), vec3( 0.0 ), vec3( 0.0 ), vec3( 0.0 ) );
	vec3 totalEmissiveRadiance = emissive;
	#include <logdepthbuf_fragment>
	#include <map_fragment>
	#include <color_fragment>
	#include <alphamap_fragment>
	#include <alphatest_fragment>
	#include <alphahash_fragment>
	#include <specularmap_fragment>
	#include <normal_fragment_begin>
	#include <normal_fragment_maps>
	#include <emissivemap_fragment>
	#include <lights_phong_fragment>
	#include <lights_fragment_begin>
	#include <lights_fragment_maps>
	#include <lights_fragment_end>
	#include <aomap_fragment>
	vec3 outgoingLight = reflectedLight.directDiffuse + reflectedLight.indirectDiffuse + reflectedLight.directSpecular + reflectedLight.indirectSpecular + totalEmissiveRadiance;
	#include <envmap_fragment>
	#include <opaque_fragment>
	#include <tonemapping_fragment>
	#include <colorspace_fragment>
	#include <fog_fragment>
	#include <premultiplied_alpha_fragment>
	#include <dithering_fragment>
}`,Nx=`#define STANDARD
varying vec3 vViewPosition;
#ifdef USE_TRANSMISSION
	varying vec3 vWorldPosition;
#endif
#include <common>
#include <batching_pars_vertex>
#include <uv_pars_vertex>
#include <displacementmap_pars_vertex>
#include <color_pars_vertex>
#include <fog_pars_vertex>
#include <normal_pars_vertex>
#include <morphtarget_pars_vertex>
#include <skinning_pars_vertex>
#include <shadowmap_pars_vertex>
#include <logdepthbuf_pars_vertex>
#include <clipping_planes_pars_vertex>
void main() {
	#include <uv_vertex>
	#include <color_vertex>
	#include <morphinstance_vertex>
	#include <morphcolor_vertex>
	#include <batching_vertex>
	#include <beginnormal_vertex>
	#include <morphnormal_vertex>
	#include <skinbase_vertex>
	#include <skinnormal_vertex>
	#include <defaultnormal_vertex>
	#include <normal_vertex>
	#include <begin_vertex>
	#include <morphtarget_vertex>
	#include <skinning_vertex>
	#include <displacementmap_vertex>
	#include <project_vertex>
	#include <logdepthbuf_vertex>
	#include <clipping_planes_vertex>
	vViewPosition = - mvPosition.xyz;
	#include <worldpos_vertex>
	#include <shadowmap_vertex>
	#include <fog_vertex>
#ifdef USE_TRANSMISSION
	vWorldPosition = worldPosition.xyz;
#endif
}`,kx=`#define STANDARD
#ifdef PHYSICAL
	#define IOR
	#define USE_SPECULAR
#endif
uniform vec3 diffuse;
uniform vec3 emissive;
uniform float roughness;
uniform float metalness;
uniform float opacity;
#ifdef IOR
	uniform float ior;
#endif
#ifdef USE_SPECULAR
	uniform float specularIntensity;
	uniform vec3 specularColor;
	#ifdef USE_SPECULAR_COLORMAP
		uniform sampler2D specularColorMap;
	#endif
	#ifdef USE_SPECULAR_INTENSITYMAP
		uniform sampler2D specularIntensityMap;
	#endif
#endif
#ifdef USE_CLEARCOAT
	uniform float clearcoat;
	uniform float clearcoatRoughness;
#endif
#ifdef USE_DIFFUSE_ROUGHNESS
	uniform float diffuseRoughness;
	#ifdef USE_DIFFUSE_ROUGHNESSMAP
		uniform sampler2D diffuseRoughnessMap;
	#endif
#endif
#ifdef USE_DISPERSION
	uniform float dispersion;
#endif
#ifdef USE_RETROREFLECTION
	uniform float retroreflectivity;
#endif
#ifdef USE_IRIDESCENCE
	uniform float iridescence;
	uniform float iridescenceIOR;
	uniform float iridescenceThicknessMinimum;
	uniform float iridescenceThicknessMaximum;
#endif
#ifdef USE_SHEEN
	uniform vec3 sheenColor;
	uniform float sheenRoughness;
	#ifdef USE_SHEEN_COLORMAP
		uniform sampler2D sheenColorMap;
	#endif
	#ifdef USE_SHEEN_ROUGHNESSMAP
		uniform sampler2D sheenRoughnessMap;
	#endif
#endif
#ifdef USE_ANISOTROPY
	uniform vec2 anisotropyVector;
	#ifdef USE_ANISOTROPYMAP
		uniform sampler2D anisotropyMap;
	#endif
#endif
varying vec3 vViewPosition;
#include <common>
#include <dithering_pars_fragment>
#include <color_pars_fragment>
#include <uv_pars_fragment>
#include <map_pars_fragment>
#include <alphamap_pars_fragment>
#include <alphatest_pars_fragment>
#include <alphahash_pars_fragment>
#include <aomap_pars_fragment>
#include <lightmap_pars_fragment>
#include <emissivemap_pars_fragment>
#include <iridescence_fragment>
#include <envmap_common_pars_fragment>
#include <envmap_physical_pars_fragment>
#include <fog_pars_fragment>
#include <lights_pars_begin>
#include <normal_pars_fragment>
#include <lights_physical_pars_fragment>
#include <transmission_pars_fragment>
#include <shadowmap_pars_fragment>
#include <bumpmap_pars_fragment>
#include <normalmap_pars_fragment>
#include <clearcoat_pars_fragment>
#include <iridescence_pars_fragment>
#include <roughnessmap_pars_fragment>
#include <metalnessmap_pars_fragment>
#include <logdepthbuf_pars_fragment>
#include <clipping_planes_pars_fragment>
void main() {
	vec4 diffuseColor = vec4( diffuse, opacity );
	#include <clipping_planes_fragment>
	ReflectedLight reflectedLight = ReflectedLight( vec3( 0.0 ), vec3( 0.0 ), vec3( 0.0 ), vec3( 0.0 ) );
	vec3 totalEmissiveRadiance = emissive;
	#include <logdepthbuf_fragment>
	#include <map_fragment>
	#include <color_fragment>
	#include <alphamap_fragment>
	#include <alphatest_fragment>
	#include <alphahash_fragment>
	#include <roughnessmap_fragment>
	#include <metalnessmap_fragment>
	#include <normal_fragment_begin>
	#include <normal_fragment_maps>
	#include <clearcoat_normal_fragment_begin>
	#include <clearcoat_normal_fragment_maps>
	#include <emissivemap_fragment>
	#include <lights_physical_fragment>
	#include <lights_fragment_begin>
	#include <lights_fragment_maps>
	#include <lights_fragment_end>
	#include <aomap_fragment>
	vec3 totalDiffuse = reflectedLight.directDiffuse + reflectedLight.indirectDiffuse;
	vec3 totalSpecular = reflectedLight.directSpecular + reflectedLight.indirectSpecular;
	#include <transmission_fragment>
	vec3 outgoingLight = totalDiffuse + totalSpecular + totalEmissiveRadiance;
	#ifdef USE_SHEEN
 
		outgoingLight = outgoingLight + sheenSpecularDirect + sheenSpecularIndirect;
 
 	#endif
	#ifdef USE_CLEARCOAT
		float dotNVcc = saturate( dot( geometryClearcoatNormal, geometryViewDir ) );
		vec3 Fcc = F_Schlick( material.clearcoatF0, material.clearcoatF90, dotNVcc );
		outgoingLight = outgoingLight * ( 1.0 - material.clearcoat * Fcc ) + ( clearcoatSpecularDirect + clearcoatSpecularIndirect ) * material.clearcoat;
	#endif
	#include <opaque_fragment>
	#include <tonemapping_fragment>
	#include <colorspace_fragment>
	#include <fog_fragment>
	#include <premultiplied_alpha_fragment>
	#include <dithering_fragment>
}`,Fx=`#define TOON
varying vec3 vViewPosition;
#include <common>
#include <batching_pars_vertex>
#include <uv_pars_vertex>
#include <displacementmap_pars_vertex>
#include <color_pars_vertex>
#include <fog_pars_vertex>
#include <normal_pars_vertex>
#include <morphtarget_pars_vertex>
#include <skinning_pars_vertex>
#include <shadowmap_pars_vertex>
#include <logdepthbuf_pars_vertex>
#include <clipping_planes_pars_vertex>
void main() {
	#include <uv_vertex>
	#include <color_vertex>
	#include <morphinstance_vertex>
	#include <morphcolor_vertex>
	#include <batching_vertex>
	#include <beginnormal_vertex>
	#include <morphnormal_vertex>
	#include <skinbase_vertex>
	#include <skinnormal_vertex>
	#include <defaultnormal_vertex>
	#include <normal_vertex>
	#include <begin_vertex>
	#include <morphtarget_vertex>
	#include <skinning_vertex>
	#include <displacementmap_vertex>
	#include <project_vertex>
	#include <logdepthbuf_vertex>
	#include <clipping_planes_vertex>
	vViewPosition = - mvPosition.xyz;
	#include <worldpos_vertex>
	#include <shadowmap_vertex>
	#include <fog_vertex>
}`,zx=`#define TOON
uniform vec3 diffuse;
uniform vec3 emissive;
uniform float opacity;
#include <common>
#include <dithering_pars_fragment>
#include <color_pars_fragment>
#include <uv_pars_fragment>
#include <map_pars_fragment>
#include <alphamap_pars_fragment>
#include <alphatest_pars_fragment>
#include <alphahash_pars_fragment>
#include <aomap_pars_fragment>
#include <lightmap_pars_fragment>
#include <emissivemap_pars_fragment>
#include <gradientmap_pars_fragment>
#include <fog_pars_fragment>
#include <bsdfs>
#include <lights_pars_begin>
#include <normal_pars_fragment>
#include <lights_toon_pars_fragment>
#include <shadowmap_pars_fragment>
#include <bumpmap_pars_fragment>
#include <normalmap_pars_fragment>
#include <logdepthbuf_pars_fragment>
#include <clipping_planes_pars_fragment>
void main() {
	vec4 diffuseColor = vec4( diffuse, opacity );
	#include <clipping_planes_fragment>
	ReflectedLight reflectedLight = ReflectedLight( vec3( 0.0 ), vec3( 0.0 ), vec3( 0.0 ), vec3( 0.0 ) );
	vec3 totalEmissiveRadiance = emissive;
	#include <logdepthbuf_fragment>
	#include <map_fragment>
	#include <color_fragment>
	#include <alphamap_fragment>
	#include <alphatest_fragment>
	#include <alphahash_fragment>
	#include <normal_fragment_begin>
	#include <normal_fragment_maps>
	#include <emissivemap_fragment>
	#include <lights_toon_fragment>
	#include <lights_fragment_begin>
	#include <lights_fragment_maps>
	#include <lights_fragment_end>
	#include <aomap_fragment>
	vec3 outgoingLight = reflectedLight.directDiffuse + reflectedLight.indirectDiffuse + totalEmissiveRadiance;
	#include <opaque_fragment>
	#include <tonemapping_fragment>
	#include <colorspace_fragment>
	#include <fog_fragment>
	#include <premultiplied_alpha_fragment>
	#include <dithering_fragment>
}`,Ox=`uniform float size;
uniform float scale;
#include <common>
#include <color_pars_vertex>
#include <fog_pars_vertex>
#include <morphtarget_pars_vertex>
#include <logdepthbuf_pars_vertex>
#include <clipping_planes_pars_vertex>
#ifdef USE_POINTS_UV
	varying vec2 vUv;
	uniform mat3 uvTransform;
#endif
void main() {
	#ifdef USE_POINTS_UV
		vUv = ( uvTransform * vec3( uv, 1 ) ).xy;
	#endif
	#include <color_vertex>
	#include <morphinstance_vertex>
	#include <morphcolor_vertex>
	#include <begin_vertex>
	#include <morphtarget_vertex>
	#include <project_vertex>
	gl_PointSize = size;
	#ifdef USE_SIZEATTENUATION
		bool isPerspective = isPerspectiveMatrix( projectionMatrix );
		if ( isPerspective ) gl_PointSize *= ( scale / - mvPosition.z );
	#endif
	#include <logdepthbuf_vertex>
	#include <clipping_planes_vertex>
	#include <worldpos_vertex>
	#include <fog_vertex>
}`,Bx=`uniform vec3 diffuse;
uniform float opacity;
#include <common>
#include <color_pars_fragment>
#include <map_particle_pars_fragment>
#include <alphatest_pars_fragment>
#include <alphahash_pars_fragment>
#include <fog_pars_fragment>
#include <logdepthbuf_pars_fragment>
#include <clipping_planes_pars_fragment>
void main() {
	vec4 diffuseColor = vec4( diffuse, opacity );
	#include <clipping_planes_fragment>
	vec3 outgoingLight = vec3( 0.0 );
	#include <logdepthbuf_fragment>
	#include <map_particle_fragment>
	#include <color_fragment>
	#include <alphatest_fragment>
	#include <alphahash_fragment>
	outgoingLight = diffuseColor.rgb;
	#include <opaque_fragment>
	#include <tonemapping_fragment>
	#include <colorspace_fragment>
	#include <fog_fragment>
	#include <premultiplied_alpha_fragment>
}`,Hx=`#include <common>
#include <batching_pars_vertex>
#include <fog_pars_vertex>
#include <morphtarget_pars_vertex>
#include <skinning_pars_vertex>
#include <logdepthbuf_pars_vertex>
#include <shadowmap_pars_vertex>
void main() {
	#include <batching_vertex>
	#include <beginnormal_vertex>
	#include <morphinstance_vertex>
	#include <morphnormal_vertex>
	#include <skinbase_vertex>
	#include <skinnormal_vertex>
	#include <defaultnormal_vertex>
	#include <begin_vertex>
	#include <morphtarget_vertex>
	#include <skinning_vertex>
	#include <project_vertex>
	#include <logdepthbuf_vertex>
	#include <worldpos_vertex>
	#include <shadowmap_vertex>
	#include <fog_vertex>
}`,Vx=`uniform vec3 color;
uniform float opacity;
#include <common>
#include <fog_pars_fragment>
#include <bsdfs>
#include <lights_pars_begin>
#include <logdepthbuf_pars_fragment>
#include <shadowmap_pars_fragment>
#include <shadowmask_pars_fragment>
void main() {
	#include <logdepthbuf_fragment>
	gl_FragColor = vec4( color, opacity * ( 1.0 - getShadowMask() ) );
	#include <tonemapping_fragment>
	#include <colorspace_fragment>
	#include <fog_fragment>
	#include <premultiplied_alpha_fragment>
}`,Gx=`uniform float rotation;
uniform vec2 center;
#include <common>
#include <uv_pars_vertex>
#include <fog_pars_vertex>
#include <logdepthbuf_pars_vertex>
#include <clipping_planes_pars_vertex>
void main() {
	#include <uv_vertex>
	vec4 mvPosition = modelViewMatrix[ 3 ];
	vec2 scale = vec2( length( modelMatrix[ 0 ].xyz ), length( modelMatrix[ 1 ].xyz ) );
	#ifndef USE_SIZEATTENUATION
		bool isPerspective = isPerspectiveMatrix( projectionMatrix );
		if ( isPerspective ) scale *= - mvPosition.z;
	#endif
	vec2 alignedPosition = ( position.xy - ( center - vec2( 0.5 ) ) ) * scale;
	vec2 rotatedPosition;
	rotatedPosition.x = cos( rotation ) * alignedPosition.x - sin( rotation ) * alignedPosition.y;
	rotatedPosition.y = sin( rotation ) * alignedPosition.x + cos( rotation ) * alignedPosition.y;
	mvPosition.xy += rotatedPosition;
	gl_Position = projectionMatrix * mvPosition;
	#include <logdepthbuf_vertex>
	#include <clipping_planes_vertex>
	#include <fog_vertex>
}`,Wx=`uniform vec3 diffuse;
uniform float opacity;
#include <common>
#include <uv_pars_fragment>
#include <map_pars_fragment>
#include <alphamap_pars_fragment>
#include <alphatest_pars_fragment>
#include <alphahash_pars_fragment>
#include <fog_pars_fragment>
#include <logdepthbuf_pars_fragment>
#include <clipping_planes_pars_fragment>
void main() {
	vec4 diffuseColor = vec4( diffuse, opacity );
	#include <clipping_planes_fragment>
	vec3 outgoingLight = vec3( 0.0 );
	#include <logdepthbuf_fragment>
	#include <map_fragment>
	#include <alphamap_fragment>
	#include <alphatest_fragment>
	#include <alphahash_fragment>
	outgoingLight = diffuseColor.rgb;
	#include <opaque_fragment>
	#include <tonemapping_fragment>
	#include <colorspace_fragment>
	#include <fog_fragment>
}`,Xe={alphahash_fragment:dv,alphahash_pars_fragment:fv,alphamap_fragment:pv,alphamap_pars_fragment:mv,alphatest_fragment:gv,alphatest_pars_fragment:vv,aomap_fragment:yv,aomap_pars_fragment:xv,batching_pars_vertex:_v,batching_vertex:bv,begin_vertex:Sv,beginnormal_vertex:Mv,bsdfs:wv,iridescence_fragment:Tv,bumpmap_pars_fragment:Ev,clipping_planes_fragment:Av,clipping_planes_pars_fragment:Rv,clipping_planes_pars_vertex:Cv,clipping_planes_vertex:Pv,color_fragment:Iv,color_pars_fragment:Dv,color_pars_vertex:Lv,color_vertex:Uv,common:Nv,defaultnormal_vertex:kv,displacementmap_pars_vertex:Fv,displacementmap_vertex:zv,emissivemap_fragment:Ov,emissivemap_pars_fragment:Bv,colorspace_fragment:Hv,colorspace_pars_fragment:Vv,envmap_fragment:Gv,envmap_common_pars_fragment:Wv,envmap_pars_fragment:Xv,envmap_pars_vertex:qv,envmap_physical_pars_fragment:ny,envmap_vertex:Yv,fog_vertex:Zv,fog_pars_vertex:jv,fog_fragment:Kv,fog_pars_fragment:$v,gradientmap_pars_fragment:Jv,lightmap_pars_fragment:Qv,lights_lambert_fragment:ey,lights_lambert_pars_fragment:ty,lights_pars_begin:iy,lights_toon_fragment:sy,lights_toon_pars_fragment:ry,lights_phong_fragment:oy,lights_phong_pars_fragment:ay,lights_physical_fragment:ly,lights_physical_pars_fragment:cy,lights_fragment_begin:hy,lights_fragment_maps:uy,lights_fragment_end:dy,lightprobes_pars_fragment:fy,logdepthbuf_fragment:py,logdepthbuf_pars_fragment:my,logdepthbuf_pars_vertex:gy,logdepthbuf_vertex:vy,map_fragment:yy,map_pars_fragment:xy,map_particle_fragment:_y,map_particle_pars_fragment:by,metalnessmap_fragment:Sy,metalnessmap_pars_fragment:My,morphinstance_vertex:wy,morphcolor_vertex:Ty,morphnormal_vertex:Ey,morphtarget_pars_vertex:Ay,morphtarget_vertex:Ry,normal_fragment_begin:Cy,normal_fragment_maps:Py,normal_pars_fragment:Iy,normal_pars_vertex:Dy,normal_vertex:Ly,normalmap_pars_fragment:Uy,clearcoat_normal_fragment_begin:Ny,clearcoat_normal_fragment_maps:ky,clearcoat_pars_fragment:Fy,iridescence_pars_fragment:zy,opaque_fragment:Oy,packing:By,premultiplied_alpha_fragment:Hy,project_vertex:Vy,dithering_fragment:Gy,dithering_pars_fragment:Wy,roughnessmap_fragment:Xy,roughnessmap_pars_fragment:qy,shadowmap_pars_fragment:Yy,shadowmap_pars_vertex:Zy,shadowmap_vertex:jy,shadowmask_pars_fragment:Ky,skinbase_vertex:$y,skinning_pars_vertex:Jy,skinning_vertex:Qy,skinnormal_vertex:ex,specularmap_fragment:tx,specularmap_pars_fragment:ix,tonemapping_fragment:nx,tonemapping_pars_fragment:sx,transmission_fragment:rx,transmission_pars_fragment:ox,uv_pars_fragment:ax,uv_pars_vertex:lx,uv_vertex:cx,worldpos_vertex:hx,background_vert:ux,background_frag:dx,backgroundCube_vert:fx,backgroundCube_frag:px,cube_vert:mx,cube_frag:gx,depth_vert:vx,depth_frag:yx,distance_vert:xx,distance_frag:_x,equirect_vert:bx,equirect_frag:Sx,linedashed_vert:Mx,linedashed_frag:wx,meshbasic_vert:Tx,meshbasic_frag:Ex,meshlambert_vert:Ax,meshlambert_frag:Rx,meshmatcap_vert:Cx,meshmatcap_frag:Px,meshnormal_vert:Ix,meshnormal_frag:Dx,meshphong_vert:Lx,meshphong_frag:Ux,meshphysical_vert:Nx,meshphysical_frag:kx,meshtoon_vert:Fx,meshtoon_frag:zx,points_vert:Ox,points_frag:Bx,shadow_vert:Hx,shadow_frag:Vx,sprite_vert:Gx,sprite_frag:Wx},be={common:{diffuse:{value:new L(16777215)},opacity:{value:1},map:{value:null},mapTransform:{value:new Oe},alphaMap:{value:null},alphaMapTransform:{value:new Oe},alphaTest:{value:0}},specularmap:{specularMap:{value:null},specularMapTransform:{value:new Oe}},envmap:{envMap:{value:null},envMapRotation:{value:new Oe},reflectivity:{value:1},ior:{value:1.5},refractionRatio:{value:.98},dfgLUT:{value:null}},aomap:{aoMap:{value:null},aoMapIntensity:{value:1},aoMapTransform:{value:new Oe}},lightmap:{lightMap:{value:null},lightMapIntensity:{value:1},lightMapTransform:{value:new Oe}},bumpmap:{bumpMap:{value:null},bumpMapTransform:{value:new Oe},bumpScale:{value:1}},normalmap:{normalMap:{value:null},normalMapTransform:{value:new Oe},normalScale:{value:new oe(1,1)}},displacementmap:{displacementMap:{value:null},displacementMapTransform:{value:new Oe},displacementScale:{value:1},displacementBias:{value:0}},emissivemap:{emissiveMap:{value:null},emissiveMapTransform:{value:new Oe}},metalnessmap:{metalnessMap:{value:null},metalnessMapTransform:{value:new Oe}},roughnessmap:{roughnessMap:{value:null},roughnessMapTransform:{value:new Oe}},gradientmap:{gradientMap:{value:null}},fog:{fogDensity:{value:25e-5},fogNear:{value:1},fogFar:{value:2e3},fogColor:{value:new L(16777215)}},lights:{ambientLightColor:{value:[]},lightProbe:{value:[]},sunLights:{value:[],properties:{direction:{},color:{}}},sunLightShadows:{value:[],properties:{shadowIntensity:1,shadowBias:{},shadowNormalBias:{},shadowRadius:{},shadowMapSize:{}}},sunShadowMatrix:{value:[]},sunShadowCascade:{value:[]},directionalLights:{value:[],properties:{direction:{},color:{}}},directionalLightShadows:{value:[],properties:{shadowIntensity:1,shadowBias:{},shadowNormalBias:{},shadowRadius:{},shadowMapSize:{}}},directionalShadowMatrix:{value:[]},spotLights:{value:[],properties:{color:{},position:{},direction:{},distance:{},coneCos:{},penumbraCos:{},decay:{}}},spotLightShadows:{value:[],properties:{shadowIntensity:1,shadowBias:{},shadowNormalBias:{},shadowRadius:{},shadowMapSize:{}}},spotLightMap:{value:[]},spotLightMatrix:{value:[]},pointLights:{value:[],properties:{color:{},position:{},decay:{},distance:{}}},pointLightShadows:{value:[],properties:{shadowIntensity:1,shadowBias:{},shadowNormalBias:{},shadowRadius:{},shadowMapSize:{},shadowCameraNear:{},shadowCameraFar:{}}},pointShadowMatrix:{value:[]},hemisphereLights:{value:[],properties:{direction:{},skyColor:{},groundColor:{}}},rectAreaLights:{value:[],properties:{color:{},position:{},width:{},height:{}}},ltc_1:{value:null},ltc_2:{value:null},probesSH:{value:[]},probesMin:{value:[]},probesMax:{value:[]},probesResolution:{value:[]}},points:{diffuse:{value:new L(16777215)},opacity:{value:1},size:{value:1},scale:{value:1},map:{value:null},alphaMap:{value:null},alphaMapTransform:{value:new Oe},alphaTest:{value:0},uvTransform:{value:new Oe}},sprite:{diffuse:{value:new L(16777215)},opacity:{value:1},center:{value:new oe(.5,.5)},rotation:{value:0},map:{value:null},mapTransform:{value:new Oe},alphaMap:{value:null},alphaMapTransform:{value:new Oe},alphaTest:{value:0}}},on={basic:{uniforms:ci([be.common,be.specularmap,be.envmap,be.aomap,be.lightmap,be.fog]),vertexShader:Xe.meshbasic_vert,fragmentShader:Xe.meshbasic_frag},lambert:{uniforms:ci([be.common,be.specularmap,be.envmap,be.aomap,be.lightmap,be.emissivemap,be.bumpmap,be.normalmap,be.displacementmap,be.fog,be.lights,{emissive:{value:new L(0)},envMapIntensity:{value:1}}]),vertexShader:Xe.meshlambert_vert,fragmentShader:Xe.meshlambert_frag},phong:{uniforms:ci([be.common,be.specularmap,be.envmap,be.aomap,be.lightmap,be.emissivemap,be.bumpmap,be.normalmap,be.displacementmap,be.fog,be.lights,{emissive:{value:new L(0)},specular:{value:new L(1118481)},shininess:{value:30},envMapIntensity:{value:1}}]),vertexShader:Xe.meshphong_vert,fragmentShader:Xe.meshphong_frag},standard:{uniforms:ci([be.common,be.envmap,be.aomap,be.lightmap,be.emissivemap,be.bumpmap,be.normalmap,be.displacementmap,be.roughnessmap,be.metalnessmap,be.fog,be.lights,{emissive:{value:new L(0)},roughness:{value:1},metalness:{value:0},envMapIntensity:{value:1}}]),vertexShader:Xe.meshphysical_vert,fragmentShader:Xe.meshphysical_frag},toon:{uniforms:ci([be.common,be.aomap,be.lightmap,be.emissivemap,be.bumpmap,be.normalmap,be.displacementmap,be.gradientmap,be.fog,be.lights,{emissive:{value:new L(0)}}]),vertexShader:Xe.meshtoon_vert,fragmentShader:Xe.meshtoon_frag},matcap:{uniforms:ci([be.common,be.bumpmap,be.normalmap,be.displacementmap,be.fog,{matcap:{value:null}}]),vertexShader:Xe.meshmatcap_vert,fragmentShader:Xe.meshmatcap_frag},points:{uniforms:ci([be.points,be.fog]),vertexShader:Xe.points_vert,fragmentShader:Xe.points_frag},dashed:{uniforms:ci([be.common,be.fog,{scale:{value:1},dashSize:{value:1},totalSize:{value:2}}]),vertexShader:Xe.linedashed_vert,fragmentShader:Xe.linedashed_frag},depth:{uniforms:ci([be.common,be.displacementmap]),vertexShader:Xe.depth_vert,fragmentShader:Xe.depth_frag},normal:{uniforms:ci([be.common,be.bumpmap,be.normalmap,be.displacementmap,{opacity:{value:1}}]),vertexShader:Xe.meshnormal_vert,fragmentShader:Xe.meshnormal_frag},sprite:{uniforms:ci([be.sprite,be.fog]),vertexShader:Xe.sprite_vert,fragmentShader:Xe.sprite_frag},background:{uniforms:{uvTransform:{value:new Oe},t2D:{value:null},backgroundIntensity:{value:1}},vertexShader:Xe.background_vert,fragmentShader:Xe.background_frag},backgroundCube:{uniforms:{envMap:{value:null},backgroundBlurriness:{value:0},backgroundIntensity:{value:1},backgroundRotation:{value:new Oe}},vertexShader:Xe.backgroundCube_vert,fragmentShader:Xe.backgroundCube_frag},cube:{uniforms:{tCube:{value:null},tFlip:{value:-1},opacity:{value:1}},vertexShader:Xe.cube_vert,fragmentShader:Xe.cube_frag},equirect:{uniforms:{tEquirect:{value:null}},vertexShader:Xe.equirect_vert,fragmentShader:Xe.equirect_frag},distance:{uniforms:ci([be.common,be.displacementmap,{referencePosition:{value:new P},nearDistance:{value:1},farDistance:{value:1e3}}]),vertexShader:Xe.distance_vert,fragmentShader:Xe.distance_frag},shadow:{uniforms:ci([be.lights,be.fog,{color:{value:new L(0)},opacity:{value:1}}]),vertexShader:Xe.shadow_vert,fragmentShader:Xe.shadow_frag}};on.physical={uniforms:ci([on.standard.uniforms,{clearcoat:{value:0},clearcoatMap:{value:null},clearcoatMapTransform:{value:new Oe},clearcoatNormalMap:{value:null},clearcoatNormalMapTransform:{value:new Oe},clearcoatNormalScale:{value:new oe(1,1)},clearcoatRoughness:{value:0},clearcoatRoughnessMap:{value:null},clearcoatRoughnessMapTransform:{value:new Oe},diffuseRoughness:{value:0},diffuseRoughnessMap:{value:null},diffuseRoughnessMapTransform:{value:new Oe},dispersion:{value:0},retroreflectivity:{value:0},iridescence:{value:0},iridescenceMap:{value:null},iridescenceMapTransform:{value:new Oe},iridescenceIOR:{value:1.3},iridescenceThicknessMinimum:{value:100},iridescenceThicknessMaximum:{value:400},iridescenceThicknessMap:{value:null},iridescenceThicknessMapTransform:{value:new Oe},sheen:{value:0},sheenColor:{value:new L(0)},sheenColorMap:{value:null},sheenColorMapTransform:{value:new Oe},sheenRoughness:{value:1},sheenRoughnessMap:{value:null},sheenRoughnessMapTransform:{value:new Oe},transmission:{value:0},transmissionMap:{value:null},transmissionMapTransform:{value:new Oe},transmissionSamplerSize:{value:new oe},transmissionSamplerMap:{value:null},thickness:{value:0},thicknessMap:{value:null},thicknessMapTransform:{value:new Oe},attenuationDistance:{value:0},attenuationColor:{value:new L(0)},specularColor:{value:new L(1,1,1)},specularColorMap:{value:null},specularColorMapTransform:{value:new Oe},specularIntensity:{value:1},specularIntensityMap:{value:null},specularIntensityMapTransform:{value:new Oe},anisotropyVector:{value:new oe},anisotropyMap:{value:null},anisotropyMapTransform:{value:new Oe}}]),vertexShader:Xe.meshphysical_vert,fragmentShader:Xe.meshphysical_frag};var Sl={r:0,b:0,g:0},Xx=new at,ff=new Oe;ff.set(-1,0,0,0,1,0,0,0,1);function qx(t,e,i,n,s,r){let o=new L(0),a=s===!0?0:1,l,c,h=null,d=0,u=null;function f(x){let E=x.isScene===!0?x.background:null;if(E&&E.isTexture){let _=x.backgroundBlurriness>0;E=e.get(E,_)}return E}function g(x){let E=!1,_=f(x);_===null?m(o,a):_&&_.isColor&&(m(_,1),E=!0);let T=t.xr.getEnvironmentBlendMode();T==="additive"?i.buffers.color.setClear(0,0,0,1,r):T==="alpha-blend"&&i.buffers.color.setClear(0,0,0,0,r),(t.autoClear||E)&&(i.buffers.depth.setTest(!0),i.buffers.depth.setMask(!0),i.buffers.color.setMask(!0),t.clear(t.autoClearColor,t.autoClearDepth,t.autoClearStencil))}function y(x,E){let _=f(E);_&&_.isCubeTexture?(c===void 0&&(c=new qe(new Zn(1,1,1),new ve({name:"BackgroundCubeMaterial",uniforms:Rs(on.backgroundCube.uniforms),vertexShader:on.backgroundCube.vertexShader,fragmentShader:on.backgroundCube.fragmentShader,side:ei,depthTest:!1,depthWrite:!1,fog:!1,allowOverride:!1})),c.geometry.deleteAttribute("normal"),c.geometry.deleteAttribute("uv"),c.onBeforeRender=function(T,w,v){this.matrixWorld.copyPosition(v.matrixWorld)},Object.defineProperty(c.material,"envMap",{get:function(){return this.uniforms.envMap.value}}),n.update(c)),c.material.uniforms.envMap.value=_,c.material.uniforms.backgroundBlurriness.value=E.backgroundBlurriness,c.material.uniforms.backgroundIntensity.value=E.backgroundIntensity,c.material.uniforms.backgroundRotation.value.setFromMatrix4(Xx.makeRotationFromEuler(E.backgroundRotation)).transpose(),_.isRenderTargetTexture===!1&&c.material.uniforms.backgroundRotation.value.premultiply(ff),c.material.toneMapped=Ze.getTransfer(_.colorSpace)!==ot,(h!==_||d!==_.version||u!==t.toneMapping)&&(c.material.needsUpdate=!0,h=_,d=_.version,u=t.toneMapping),c.layers.enableAll(),x.unshift(c,c.geometry,c.material,0,0,null)):_&&_.isTexture&&(l===void 0&&(l=new qe(new Ct(2,2),new ve({name:"BackgroundMaterial",uniforms:Rs(on.background.uniforms),vertexShader:on.background.vertexShader,fragmentShader:on.background.fragmentShader,side:sn,depthTest:!1,depthWrite:!1,fog:!1,allowOverride:!1})),l.geometry.deleteAttribute("normal"),Object.defineProperty(l.material,"map",{get:function(){return this.uniforms.t2D.value}}),n.update(l)),l.material.uniforms.t2D.value=_,l.material.uniforms.backgroundIntensity.value=E.backgroundIntensity,l.material.toneMapped=Ze.getTransfer(_.colorSpace)!==ot,_.matrixAutoUpdate===!0&&_.updateMatrix(),l.material.uniforms.uvTransform.value.copy(_.matrix),(h!==_||d!==_.version||u!==t.toneMapping)&&(l.material.needsUpdate=!0,h=_,d=_.version,u=t.toneMapping),l.layers.enableAll(),x.unshift(l,l.geometry,l.material,0,0,null))}function m(x,E){x.getRGB(Sl,jc(t)),i.buffers.color.setClear(Sl.r,Sl.g,Sl.b,E,r)}function p(){c!==void 0&&(c.geometry.dispose(),c.material.dispose(),c=void 0),l!==void 0&&(l.geometry.dispose(),l.material.dispose(),l=void 0)}return{getClearColor:function(){return o},setClearColor:function(x,E=1){o.set(x),a=E,m(o,a)},getClearAlpha:function(){return a},setClearAlpha:function(x){a=x,m(o,a)},render:g,addToRenderList:y,dispose:p}}function Yx(t,e){let i=t.getParameter(t.MAX_VERTEX_ATTRIBS),n={},s=u(null),r=s,o=!1;function a(U,k,O,R,F){let X=!1,H=d(U,R,O,k);r!==H&&(r=H,c(r.object)),X=f(U,R,O,F),X&&g(U,R,O,F),F!==null&&e.update(F,t.ELEMENT_ARRAY_BUFFER),(X||o)&&(o=!1,_(U,k,O,R),F!==null&&t.bindBuffer(t.ELEMENT_ARRAY_BUFFER,e.get(F).buffer))}function l(){return t.createVertexArray()}function c(U){return t.bindVertexArray(U)}function h(U){return t.deleteVertexArray(U)}function d(U,k,O,R){let F=R.wireframe===!0,X=n[k.id];X===void 0&&(X={},n[k.id]=X);let H=U.isInstancedMesh===!0?U.id:0,te=X[H];te===void 0&&(te={},X[H]=te);let q=te[O.id];q===void 0&&(q={},te[O.id]=q);let J=q[F];return J===void 0&&(J=u(l()),q[F]=J),J}function u(U){let k=[],O=[],R=[];for(let F=0;F<i;F++)k[F]=0,O[F]=0,R[F]=0;return{geometry:null,program:null,wireframe:!1,newAttributes:k,enabledAttributes:O,attributeDivisors:R,object:U,attributes:{},index:null}}function f(U,k,O,R){let F=r.attributes,X=k.attributes,H=0,te=O.getAttributes();for(let q in te)if(te[q].location>=0){let ie=F[q],Me=X[q];if(Me===void 0&&(q==="instanceMatrix"&&U.instanceMatrix&&(Me=U.instanceMatrix),q==="instanceColor"&&U.instanceColor&&(Me=U.instanceColor)),ie===void 0||ie.attribute!==Me||Me&&ie.data!==Me.data)return!0;H++}return r.attributesNum!==H||r.index!==R}function g(U,k,O,R){let F={},X=k.attributes,H=0,te=O.getAttributes();for(let q in te)if(te[q].location>=0){let ie=X[q];ie===void 0&&(q==="instanceMatrix"&&U.instanceMatrix&&(ie=U.instanceMatrix),q==="instanceColor"&&U.instanceColor&&(ie=U.instanceColor));let Me={};Me.attribute=ie,ie&&ie.data&&(Me.data=ie.data),F[q]=Me,H++}r.attributes=F,r.attributesNum=H,r.index=R}function y(){let U=r.newAttributes;for(let k=0,O=U.length;k<O;k++)U[k]=0}function m(U){p(U,0)}function p(U,k){let O=r.newAttributes,R=r.enabledAttributes,F=r.attributeDivisors;O[U]=1,R[U]===0&&(t.enableVertexAttribArray(U),R[U]=1),F[U]!==k&&(t.vertexAttribDivisor(U,k),F[U]=k)}function x(){let U=r.newAttributes,k=r.enabledAttributes;for(let O=0,R=k.length;O<R;O++)k[O]!==U[O]&&(t.disableVertexAttribArray(O),k[O]=0)}function E(U,k,O,R,F,X,H){H===!0?t.vertexAttribIPointer(U,k,O,F,X):t.vertexAttribPointer(U,k,O,R,F,X)}function _(U,k,O,R){y();let F=R.attributes,X=O.getAttributes(),H=k.defaultAttributeValues;for(let te in X){let q=X[te];if(q.location>=0){let J=F[te];if(J===void 0&&(te==="instanceMatrix"&&U.instanceMatrix&&(J=U.instanceMatrix),te==="instanceColor"&&U.instanceColor&&(J=U.instanceColor)),J!==void 0){let ie=J.normalized,Me=J.itemSize,Pe=e.get(J);if(Pe===void 0)continue;let Z=Pe.buffer,ae=Pe.type,ye=Pe.bytesPerElement,xe=ae===t.INT||ae===t.UNSIGNED_INT||J.gpuType===za;if(J.isInterleavedBufferAttribute){let se=J.data,Te=se.isInterleavedBuffer===!0?se.stride:se.itemSize,ze=J.offset;if(se.isInstancedInterleavedBuffer||se.isInstancedBufferAttribute){for(let Le=0;Le<q.locationSize;Le++)p(q.location+Le,se.meshPerAttribute);U.isInstancedMesh!==!0&&R._maxInstanceCount===void 0&&(R._maxInstanceCount=se.meshPerAttribute*se.count)}else for(let Le=0;Le<q.locationSize;Le++)m(q.location+Le);t.bindBuffer(t.ARRAY_BUFFER,Z);for(let Le=0;Le<q.locationSize;Le++)E(q.location+Le,Me/q.locationSize,ae,ie,Te*ye,(ze+Me/q.locationSize*Le)*ye,xe)}else{if(J.isInstancedBufferAttribute){for(let se=0;se<q.locationSize;se++)p(q.location+se,J.meshPerAttribute);U.isInstancedMesh!==!0&&R._maxInstanceCount===void 0&&(R._maxInstanceCount=J.meshPerAttribute*J.count)}else for(let se=0;se<q.locationSize;se++)m(q.location+se);t.bindBuffer(t.ARRAY_BUFFER,Z);for(let se=0;se<q.locationSize;se++)E(q.location+se,Me/q.locationSize,ae,ie,Me*ye,Me/q.locationSize*se*ye,xe)}}else if(H!==void 0){let ie=H[te];if(ie!==void 0)switch(ie.length){case 2:t.vertexAttrib2fv(q.location,ie);break;case 3:t.vertexAttrib3fv(q.location,ie);break;case 4:t.vertexAttrib4fv(q.location,ie);break;default:t.vertexAttrib1fv(q.location,ie)}}}}x()}function T(){I();for(let U in n){let k=n[U];for(let O in k){let R=k[O];for(let F in R){let X=R[F];for(let H in X)h(X[H].object),delete X[H];delete R[F]}}delete n[U]}}function w(U){if(n[U.id]===void 0)return;let k=n[U.id];for(let O in k){let R=k[O];for(let F in R){let X=R[F];for(let H in X)h(X[H].object),delete X[H];delete R[F]}}delete n[U.id]}function v(U){for(let k in n){let O=n[k];for(let R in O){let F=O[R];if(F[U.id]===void 0)continue;let X=F[U.id];for(let H in X)h(X[H].object),delete X[H];delete F[U.id]}}}function S(U){for(let k in n){let O=n[k],R=U.isInstancedMesh===!0?U.id:0,F=O[R];if(F!==void 0){for(let X in F){let H=F[X];for(let te in H)h(H[te].object),delete H[te];delete F[X]}delete O[R],Object.keys(O).length===0&&delete n[k]}}}function I(){C(),o=!0,r!==s&&(r=s,c(r.object))}function C(){s.geometry=null,s.program=null,s.wireframe=!1}return{setup:a,reset:I,resetDefaultState:C,dispose:T,releaseStatesOfGeometry:w,releaseStatesOfObject:S,releaseStatesOfProgram:v,initAttributes:y,enableAttribute:m,disableUnusedAttributes:x}}function Zx(t,e,i){let n;function s(l){n=l}function r(l,c){t.drawArrays(n,l,c),i.update(c,n,1)}function o(l,c,h){h!==0&&(t.drawArraysInstanced(n,l,c,h),i.update(c,n,h))}function a(l,c,h){if(h===0)return;e.get("WEBGL_multi_draw").multiDrawArraysWEBGL(n,l,0,c,0,h);let u=0;for(let f=0;f<h;f++)u+=c[f];i.update(u,n,1)}this.setMode=s,this.render=r,this.renderInstances=o,this.renderMultiDraw=a}function jx(t,e,i,n){let s;function r(){if(s!==void 0)return s;if(e.has("EXT_texture_filter_anisotropic")===!0){let v=e.get("EXT_texture_filter_anisotropic");s=t.getParameter(v.MAX_TEXTURE_MAX_ANISOTROPY_EXT)}else s=0;return s}function o(v){return!(v!==ki&&n.convert(v)!==t.getParameter(t.IMPLEMENTATION_COLOR_READ_FORMAT))}function a(v){let S=v===Ot&&(e.has("EXT_color_buffer_half_float")||e.has("EXT_color_buffer_float"));return!(v!==li&&v!==$i&&!S&&n.convert(v)!==t.getParameter(t.IMPLEMENTATION_COLOR_READ_TYPE))}function l(v){if(v==="highp"){if(t.getShaderPrecisionFormat(t.VERTEX_SHADER,t.HIGH_FLOAT).precision>0&&t.getShaderPrecisionFormat(t.FRAGMENT_SHADER,t.HIGH_FLOAT).precision>0)return"highp";v="mediump"}return v==="mediump"&&t.getShaderPrecisionFormat(t.VERTEX_SHADER,t.MEDIUM_FLOAT).precision>0&&t.getShaderPrecisionFormat(t.FRAGMENT_SHADER,t.MEDIUM_FLOAT).precision>0?"mediump":"lowp"}let c=i.precision!==void 0?i.precision:"highp",h=l(c);h!==c&&(Ne("WebGLRenderer:",c,"not supported, using",h,"instead."),c=h);let d=i.reversedDepthBuffer===!0&&e.has("EXT_clip_control"),u=i.logarithmicDepthBuffer===!0&&d===!1;i.reversedDepthBuffer===!0&&d===!1&&Ne("WebGLRenderer: Unable to use reversed depth buffer due to missing EXT_clip_control extension. Fallback to default depth buffer."),i.logarithmicDepthBuffer===!0&&d===!0&&Ne("WebGLRenderer: Logarithmic depth buffer is ignored when reversed depth buffer is enabled.");let f=t.getParameter(t.MAX_TEXTURE_IMAGE_UNITS),g=t.getParameter(t.MAX_VERTEX_TEXTURE_IMAGE_UNITS),y=t.getParameter(t.MAX_TEXTURE_SIZE),m=t.getParameter(t.MAX_CUBE_MAP_TEXTURE_SIZE),p=t.getParameter(t.MAX_VERTEX_ATTRIBS),x=t.getParameter(t.MAX_VERTEX_UNIFORM_VECTORS),E=t.getParameter(t.MAX_VARYING_VECTORS),_=t.getParameter(t.MAX_FRAGMENT_UNIFORM_VECTORS),T=t.getParameter(t.MAX_SAMPLES),w=t.getParameter(t.SAMPLES);return{isWebGL2:!0,getMaxAnisotropy:r,getMaxPrecision:l,textureFormatReadable:o,textureTypeReadable:a,precision:c,logarithmicDepthBuffer:u,reversedDepthBuffer:d,maxTextures:f,maxVertexTextures:g,maxTextureSize:y,maxCubemapSize:m,maxAttributes:p,maxVertexUniforms:x,maxVaryings:E,maxFragmentUniforms:_,maxSamples:T,samples:w}}function Kx(t){let e=this,i=null,n=0,s=!1,r=!1,o=new gi,a=new Oe,l={value:null,needsUpdate:!1};this.uniform=l,this.numPlanes=0,this.numIntersection=0,this.init=function(d,u){let f=d.length!==0||u||n!==0||s;return s=u,n=d.length,f},this.beginShadows=function(){r=!0,h(null)},this.endShadows=function(){r=!1},this.setGlobalState=function(d,u){i=h(d,u,0)},this.setState=function(d,u,f){let g=d.clippingPlanes,y=d.clipIntersection,m=d.clipShadows,p=t.get(d);if(!s||g===null||g.length===0||r&&!m)r?h(null):c();else{let x=r?0:n,E=x*4,_=p.clippingState||null;l.value=_,_=h(g,u,E,f);for(let T=0;T!==E;++T)_[T]=i[T];p.clippingState=_,this.numIntersection=y?this.numPlanes:0,this.numPlanes+=x}};function c(){l.value!==i&&(l.value=i,l.needsUpdate=n>0),e.numPlanes=n,e.numIntersection=0}function h(d,u,f,g){let y=d!==null?d.length:0,m=null;if(y!==0){if(m=l.value,g!==!0||m===null){let p=f+y*4,x=u.matrixWorldInverse;a.getNormalMatrix(x),(m===null||m.length<p)&&(m=new Float32Array(p));for(let E=0,_=f;E!==y;++E,_+=4)o.copy(d[E]).applyMatrix4(x,a),o.normal.toArray(m,_),m[_+3]=o.constant}l.value=m,l.needsUpdate=!0}return e.numPlanes=y,e.numIntersection=0,m}}var _o=class extends Rt{constructor(e=1,i={}){super(e,e,i),this.isWebGLCubeRenderTarget=!0;let n={width:e,height:e,depth:1},s=[n,n,n,n,n,n];this.texture=new Vr(s),this._setTextureOptions(i),this.texture.isRenderTargetTexture=!0}fromEquirectangularTexture(e,i){this.texture.type=i.type,this.texture.colorSpace=i.colorSpace,this.texture.generateMipmaps=i.generateMipmaps,this.texture.minFilter=i.minFilter,this.texture.magFilter=i.magFilter;let n={uniforms:{tEquirect:{value:null}},vertexShader:`

				varying vec3 vWorldDirection;

				vec3 transformDirection( in vec3 dir, in mat4 matrix ) {

					return normalize( ( matrix * vec4( dir, 0.0 ) ).xyz );

				}

				void main() {

					vWorldDirection = transformDirection( position, modelMatrix );

					#include <begin_vertex>
					#include <project_vertex>

				}
			`,fragmentShader:`

				uniform sampler2D tEquirect;

				varying vec3 vWorldDirection;

				#include <common>

				void main() {

					vec3 direction = normalize( vWorldDirection );

					vec2 sampleUV = equirectUv( direction );

					gl_FragColor = texture2D( tEquirect, sampleUV );

				}
			`},s=new Zn(5,5,5),r=new ve({name:"CubemapFromEquirect",uniforms:Rs(n.uniforms),vertexShader:n.vertexShader,fragmentShader:n.fragmentShader,side:ei,blending:Tn});r.uniforms.tEquirect.value=i;let o=new qe(s,r),a=i.minFilter;return i.minFilter===yi&&(i.minFilter=Mt),new lr(1,10,this).update(e,o),i.minFilter=a,o.geometry.dispose(),o.material.dispose(),this}clear(e,i=!0,n=!0,s=!0){let r=e.getRenderTarget();for(let o=0;o<6;o++)e.setRenderTarget(this,o),e.clear(i,n,s);e.setRenderTarget(r)}},Wd=256,$x=3,Jx=20,pf=256,mf=16,Qx=3,e_=new P,t_=new L,wl=class t{constructor(e){this._renderer=e,this._cubeSize=0,this._sourceTarget=null,this._cubeCamera=new lr(1,10,null),this._boxMesh=new qe(new Zn(5,5,5),null),this._cubemapMaterial=null,this._equirectMaterial=null,this._blurMaterial=null,this._ggxMaterial=null,this._integrationMaterial=null}fromScene(e,i=0,n=.1,s=100,r={}){let{size:o=256,position:a=e_}=r,l=this._renderer;this._setSize(o);let c=this._allocateTarget(),h=this._getSourceTarget(!0);i>0&&(h.texture.mipmapsAutoUpdate=!1);let d=l.autoClear,u=l.autoClearColor,f=l.autoClearDepth,g=l.autoClearStencil,y=e.background;l.autoClear=!0,l.autoClearColor=!0,l.autoClearDepth=!0,l.autoClearStencil=!0,y===null&&(e.background=l.getClearColor(t_));let m=new lr(n,s,h);return m.position.copy(a),m.update(l,e),l.autoClear=d,l.autoClearColor=u,l.autoClearDepth=f,l.autoClearStencil=g,e.background=y,i>0&&(h.texture.mipmapsAutoUpdate=!0,this._blur(c,i)),this._applyPMREM(c),c}fromEquirectangular(e,i=null){return this._fromTexture(e,i)}fromCubemap(e,i=null){return this._fromTexture(e,i)}compileCubemapShader(){this._cubemapMaterial===null&&(this._cubemapMaterial=Yd(),this._compileMaterial(this._cubemapMaterial))}compileEquirectangularShader(){this._equirectMaterial===null&&(this._equirectMaterial=qd(),this._compileMaterial(this._equirectMaterial))}dispose(){this._sourceTarget!==null&&this._sourceTarget.dispose(),this._cubemapMaterial!==null&&this._cubemapMaterial.dispose(),this._equirectMaterial!==null&&this._equirectMaterial.dispose(),this._blurMaterial!==null&&this._blurMaterial.dispose(),this._ggxMaterial!==null&&this._ggxMaterial.dispose(),this._integrationMaterial!==null&&this._integrationMaterial.dispose(),this._boxMesh.geometry.dispose()}static lodToRoughness(e,i){return i>0?1-Math.sqrt(1-e/i):0}_setSize(e){this._cubeSize=Math.max(Wd,Yc(e))}_fromTexture(e,i){e.mapping===Ts||e.mapping===dr?this._setSize(e.image.length===0?Wd:e.image[0].width||e.image[0].image.width):this._setSize(e.image.width/4);let n=i||this._allocateTarget();return this._textureToCubemap(e),this._applyPMREM(n),n}_allocateTarget(){let e=this._cubeSize,i=Xd(e,!1,!1),n=Math.log2(e)-$x;for(let s=0;s<=n;s++)i.texture.mipmaps.push({width:e>>s,height:e>>s});return i.texture.name="PMREM",i.texture.isPMREMTexture=!0,i}_getSourceTarget(e=!1){let i=this._cubeSize,n=this._sourceTarget;return(n===null||n.width!==i||e&&n.depthBuffer===!1)&&(n!==null&&n.dispose(),this._sourceTarget=Xd(i,!0,e)),this._sourceTarget}_compileMaterial(e){this._boxMesh.material=e,this._renderer.compile(this._boxMesh,this._cubeCamera.children[0])}_renderCube(e,i,n){let s=this._boxMesh,r=this._cubeCamera;s.material=n,r.renderTarget=e,r.activeMipmapLevel=i;let o=e.width>>i;e.viewport.set(0,0,o,o),r.update(this._renderer,s),e.viewport.set(0,0,e.width,e.height)}_textureToCubemap(e){let i;e.mapping===Ts||e.mapping===dr?(this._cubemapMaterial===null&&(this._cubemapMaterial=Yd()),i=this._cubemapMaterial,i.uniforms.flipEnvMap.value=e.isRenderTargetTexture===!1?-1:1):(this._equirectMaterial===null&&(this._equirectMaterial=qd()),i=this._equirectMaterial),i.uniforms.envMap.value=e,this._renderCube(this._getSourceTarget(),0,i)}_applyPMREM(e){this._ggxMaterial===null&&(this._ggxMaterial=i_(),this._integrationMaterial=n_());let i=this._cubeSize,n=e.texture.mipmaps.length-1,s=this._ggxMaterial.uniforms;s.envMap.value=this._sourceTarget.texture;let r=this._integrationMaterial.uniforms;r.envMap.value=this._sourceTarget.texture,r.sourceLod.value=Math.log2(i/mf);for(let o=0;o<=n;o++){let a=t.lodToRoughness(o,n);if(o>n-Qx)r.roughness.value=a,this._renderCube(e,o,this._integrationMaterial);else{let l=a>0?Math.log2(i)+.5*Math.log2(6/(pf*Math.pow(a,4)))+.5:0;s.roughness.value=a,s.lodBias.value=l,this._renderCube(e,o,this._ggxMaterial)}}}_blur(e,i){this._blurMaterial===null&&(this._blurMaterial=s_());let n=this._blurMaterial,s=n.uniforms,r=this._sourceTarget;s.sigma.value=Math.min(i,Math.PI)/Math.SQRT2,s.envMap.value=r.texture,this._renderCube(e,0,n),s.envMap.value=e.texture,this._renderCube(r,0,n)}};function Xd(t,e,i){return new _o(t,{minFilter:yi,generateMipmaps:e,type:Ot,colorSpace:Nr,depthBuffer:i})}function bo(t,e,i){return new ve({name:t,uniforms:e,vertexShader:Xe.cube_vert,fragmentShader:i,side:ei,blending:Tn,depthTest:!1,depthWrite:!1})}function i_(){return bo("PMREMGGXConvolution",{envMap:{value:null},roughness:{value:0},lodBias:{value:0}},`

		#define GGX_SAMPLES ${pf}u

		varying vec3 vWorldDirection;

		uniform samplerCube envMap;
		uniform float roughness;
		uniform float lodBias;

		#include <common>

		// Van der Corput radical inverse
		float radicalInverse_VdC( uint bits ) {

			bits = ( bits << 16u ) | ( bits >> 16u );
			bits = ( ( bits & 0x55555555u ) << 1u ) | ( ( bits & 0xAAAAAAAAu ) >> 1u );
			bits = ( ( bits & 0x33333333u ) << 2u ) | ( ( bits & 0xCCCCCCCCu ) >> 2u );
			bits = ( ( bits & 0x0F0F0F0Fu ) << 4u ) | ( ( bits & 0xF0F0F0F0u ) >> 4u );
			bits = ( ( bits & 0x00FF00FFu ) << 8u ) | ( ( bits & 0xFF00FF00u ) >> 8u );
			return float( bits ) * 2.3283064365386963e-10; // / 0x100000000

		}

		// Hammersley sequence
		vec2 hammersley( uint i, uint N ) {

			return vec2( float( i ) / float( N ), radicalInverse_VdC( i ) );

		}

		void main() {

			vec3 N = normalize( vWorldDirection );

			// For very low roughness, just sample the environment directly
			if ( roughness < 0.001 ) {

				gl_FragColor = vec4( textureLod( envMap, N, 0.0 ).rgb, 1.0 );
				return;

			}

			float alpha = roughness * roughness;
			float alpha2 = alpha * alpha;

			// Tangent space basis for VNDF sampling
			vec3 up = abs( N.z ) < 0.999 ? vec3( 0.0, 0.0, 1.0 ) : vec3( 1.0, 0.0, 0.0 );
			vec3 tangent = normalize( cross( up, N ) );
			vec3 bitangent = cross( N, tangent );

			vec3 prefilteredColor = vec3( 0.0 );
			float totalWeight = 0.0;

			for ( uint i = 0u; i < GGX_SAMPLES; i ++ ) {

				vec2 Xi = hammersley( i, GGX_SAMPLES );

				// With V = N, sample the reflected direction directly.
				float invQ = 1.0 / ( 1.0 - Xi.x + alpha2 * Xi.x );
				float NdotL = ( 1.0 - Xi.x - alpha2 * Xi.x ) * invQ;

				if ( NdotL > 0.0 ) {

					float phi = 2.0 * PI * Xi.y;
					float sinTheta = 2.0 * alpha * sqrt( Xi.x * ( 1.0 - Xi.x ) ) * invQ;
					vec3 L = N * NdotL + ( tangent * cos( phi ) + bitangent * sin( phi ) ) * sinTheta;

					// Match the source mip to the sample's solid angle. The terms
					// independent of the sample are precomputed in lodBias.
					float d = alpha2 * invQ;
					float lod = max( log2( d ) + lodBias, 0.0 );

					// Weight by NdotL for the split-sum approximation
					prefilteredColor += textureLod( envMap, L, lod ).rgb * NdotL;
					totalWeight += NdotL;

				}

			}

			gl_FragColor = vec4( prefilteredColor / totalWeight, 1.0 );

		}
	`)}function n_(){return bo("PMREMGGXIntegration",{envMap:{value:null},roughness:{value:0},sourceLod:{value:0},sourceSize:{value:mf}},`

		varying vec3 vWorldDirection;

		uniform samplerCube envMap;
		uniform float roughness;
		uniform float sourceLod;
		uniform int sourceSize;

		void main() {

			vec3 N = normalize( vWorldDirection );

			float alpha = roughness * roughness;
			float alpha2 = alpha * alpha;

			float texelSize = 2.0 / float( sourceSize );

			vec3 prefilteredColor = vec3( 0.0 );
			float totalWeight = 0.0;

			// Pair opposite texels: only the one in N's hemisphere contributes.
			for ( int face = 0; face < 3; face ++ ) {

				for ( int y = 0; y < sourceSize; y ++ ) {

					for ( int x = 0; x < sourceSize; x ++ ) {

						vec2 uv = ( vec2( x, y ) + 0.5 ) * texelSize - 1.0;
						vec3 texelDirection = face == 0 ? vec3( 1.0, uv ) : ( face == 1 ? vec3( uv.x, 1.0, uv.y ) : vec3( uv, 1.0 ) );

						float invDistance = inversesqrt( 1.0 + dot( uv, uv ) );
						float NdotL = dot( N, texelDirection );
						texelDirection *= NdotL < 0.0 ? - 1.0 : 1.0;
						NdotL = abs( NdotL ) * invDistance;

						// With V = N, NdotH squared is ( 1 + NdotL ) / 2. Common factors
						// in the GGX distribution and texel solid angle cancel when normalized.
						float d = 1.0 + alpha2 + ( alpha2 - 1.0 ) * NdotL;
						float weight = NdotL * invDistance * invDistance * invDistance / ( d * d );

						prefilteredColor += textureLod( envMap, texelDirection, sourceLod ).rgb * weight;
						totalWeight += weight;

					}

				}

			}

			gl_FragColor = vec4( prefilteredColor / totalWeight, 1.0 );

		}
	`)}function s_(){return bo("PMREMSphericalGaussianBlur",{envMap:{value:null},sigma:{value:0}},`

		#define SAMPLES ${Jx}
		#define GOLDEN_ANGLE 2.39996322973

		varying vec3 vWorldDirection;

		uniform samplerCube envMap;
		uniform float sigma;

		#include <common>

		void main() {

			vec3 outputDirection = normalize( vWorldDirection );

			vec3 up = abs( outputDirection.z ) < 0.999 ? vec3( 0.0, 0.0, 1.0 ) : vec3( 1.0, 0.0, 0.0 );
			vec3 tangent = normalize( cross( up, outputDirection ) );
			vec3 bitangent = cross( outputDirection, tangent );

			// Truncate the kernel at three standard deviations or at the antipode.
			float thetaMax = min( 3.0 * sigma, PI );
			float truncation = 1.0 - exp( - 0.5 * thetaMax * thetaMax / ( sigma * sigma ) );

			vec3 accumColor = vec3( 0.0 );
			float accumWeight = 0.0;

			for ( int i = 0; i < SAMPLES; i ++ ) {

				// Stratified inverse-CDF sampling of the Gaussian, placed on a golden-angle spiral.
				float stratum = ( float( i ) + 0.5 ) / float( SAMPLES );
				float theta = sigma * sqrt( - 2.0 * log( 1.0 - stratum * truncation ) );
				float phi = float( i ) * GOLDEN_ANGLE;

				vec3 offset = cos( phi ) * tangent + sin( phi ) * bitangent;
				vec3 sampleDirection = cos( theta ) * outputDirection + sin( theta ) * offset;

				// Correct the planar sample density to solid angle.
				float weight = sin( theta ) / theta;

				accumColor += weight * textureLod( envMap, sampleDirection, 0.0 ).rgb;
				accumWeight += weight;

			}

			gl_FragColor = vec4( accumColor / accumWeight, 1.0 );

		}
	`)}function qd(){return bo("PMREMEquirectangularToCubemap",{envMap:{value:null}},`

		varying vec3 vWorldDirection;

		uniform sampler2D envMap;

		#include <common>

		void main() {

			// Average four subpixel samples to preserve small, bright features.
			vec3 direction = normalize( vWorldDirection );
			vec3 dx = dFdx( direction ) * 0.25;
			vec3 dy = dFdy( direction ) * 0.25;

			vec3 color = textureLod( envMap, equirectUv( normalize( direction - dx - dy ) ), 0.0 ).rgb;
			color += textureLod( envMap, equirectUv( normalize( direction + dx - dy ) ), 0.0 ).rgb;
			color += textureLod( envMap, equirectUv( normalize( direction - dx + dy ) ), 0.0 ).rgb;
			color += textureLod( envMap, equirectUv( normalize( direction + dx + dy ) ), 0.0 ).rgb;
			gl_FragColor = vec4( color * 0.25, 1.0 );

		}
	`)}function Yd(){return bo("PMREMCubemapToCubemap",{envMap:{value:null},flipEnvMap:{value:-1}},`

		varying vec3 vWorldDirection;

		uniform samplerCube envMap;
		uniform float flipEnvMap;

		void main() {

			gl_FragColor = vec4( textureCube( envMap, vec3( flipEnvMap * vWorldDirection.x, vWorldDirection.yz ) ).rgb, 1.0 );

		}
	`)}function r_(t){let e=new WeakMap,i=new WeakMap,n=null;function s(u,f=!1){return u==null?null:f?o(u):r(u)}function r(u){if(u&&u.isTexture){let f=u.mapping;if(f===Na||f===ka)if(e.has(u)){let g=e.get(u).texture;return a(g,u.mapping)}else{let g=u.image;if(g&&g.height>0){let y=new _o(g.height);return y.fromEquirectangularTexture(t,u),e.set(u,y),u.addEventListener("dispose",c),a(y.texture,u.mapping)}else return null}}return u}function o(u){if(u&&u.isTexture&&u.isPMREMTexture!==!0){let f=u.mapping,g=f===Na||f===ka,y=f===Ts||f===dr;if(g||y){let m=i.get(u),p=m!==void 0?m.texture.pmremVersion:0;if(u.isRenderTargetTexture&&u.pmremVersion!==p)return n===null&&(n=new wl(t)),m=g?n.fromEquirectangular(u,m):n.fromCubemap(u,m),m.texture.pmremVersion=u.pmremVersion,i.set(u,m),m.texture;if(m!==void 0)return m.texture;{let x=u.image;return g&&x&&x.height>0||y&&x&&l(x)?(n===null&&(n=new wl(t)),m=g?n.fromEquirectangular(u):n.fromCubemap(u),m.texture.pmremVersion=u.pmremVersion,i.set(u,m),u.addEventListener("dispose",h),m.texture):null}}}return u}function a(u,f){return f===Na?u.mapping=Ts:f===ka&&(u.mapping=dr),u}function l(u){let f=0,g=6;for(let y=0;y<g;y++)u[y]!==void 0&&f++;return f===g}function c(u){let f=u.target;f.removeEventListener("dispose",c);let g=e.get(f);g!==void 0&&(e.delete(f),g.dispose())}function h(u){let f=u.target;f.removeEventListener("dispose",h);let g=i.get(f);g!==void 0&&(i.delete(f),g.dispose())}function d(){e=new WeakMap,i=new WeakMap,n!==null&&(n.dispose(),n=null)}return{get:s,dispose:d}}function o_(t){let e={};function i(n){if(e[n]!==void 0)return e[n];let s=t.getExtension(n);return e[n]=s,s}return{has:function(n){return i(n)!==null},init:function(){i("EXT_color_buffer_float"),i("WEBGL_clip_cull_distance"),i("OES_texture_float_linear"),i("EXT_color_buffer_half_float"),i("WEBGL_multisampled_render_to_texture"),i("WEBGL_render_shared_exponent")},get:function(n){let s=i(n);return s===null&&Lr("WebGLRenderer: "+n+" extension not supported."),s}}}function a_(t,e,i,n){let s={},r=new WeakMap,o=new FinalizationRegistry(g=>delete s[g]);function a(g){l(g.target)}function l(g){g.index!==null&&e.remove(g.index);for(let m in g.attributes)e.remove(g.attributes[m]);g.removeEventListener("dispose",a),delete s[g.id],o.unregister(g);let y=r.get(g);y&&(e.remove(y),r.delete(g)),n.releaseStatesOfGeometry(g),g.isInstancedBufferGeometry===!0&&delete g._maxInstanceCount,i.memory.geometries--}function c(g,y){return s[y.id]!==void 0||(y.addEventListener("dispose",a),s[y.id]=new WeakRef(y),o.register(y,y.id,y),i.memory.geometries++),y}function h(g){let y=g.attributes;for(let m in y)e.update(y[m],t.ARRAY_BUFFER)}function d(g){let y=g.index,m=g.attributes.position,p=0;if(m===void 0)return;let x=y!==null?y.array.length:m.array.length/3-1,E=m.count>=65535?Br:Or,_=new E(Math.ceil(x/3)*6,1),T=_.array;if(y!==null){let v=y.array;p=y.version;for(let S=0,I=0;S<x;S+=3){let C=v[S+0],U=v[S+1],k=v[S+2];T[I++]=C,T[I++]=U,T[I++]=U,T[I++]=k,T[I++]=k,T[I++]=C}}else{p=m.version;for(let v=0,S=0;v<x;v+=3){let I=v+0,C=v+1,U=v+2;T[S++]=I,T[S++]=C,T[S++]=C,T[S++]=U,T[S++]=U,T[S++]=I}}_.version=p;let w=r.get(g);w&&e.remove(w),r.set(g,_)}function u(g){let y=r.get(g);if(y){let m=g.index;m!==null&&y.version<m.version&&d(g)}else d(g);return r.get(g)}function f(){for(let g in s){let y=s[g].deref();y!==void 0&&l(y)}}return{get:c,update:h,getWireframeAttribute:u,dispose:f}}function l_(t,e,i){let n;function s(d){n=d}let r,o;function a(d){r=d.type,o=d.bytesPerElement}function l(d,u){t.drawElements(n,u,r,d*o),i.update(u,n,1)}function c(d,u,f){f!==0&&(t.drawElementsInstanced(n,u,r,d*o,f),i.update(u,n,f))}function h(d,u,f){if(f===0)return;e.get("WEBGL_multi_draw").multiDrawElementsWEBGL(n,u,0,r,d,0,f);let y=0;for(let m=0;m<f;m++)y+=u[m];i.update(y,n,1)}this.setMode=s,this.setIndex=a,this.render=l,this.renderInstances=c,this.renderMultiDraw=h}function c_(t){let e={geometries:0,textures:0},i={frame:0,calls:0,triangles:0,points:0,lines:0};function n(r,o,a){switch(i.calls++,o){case t.TRIANGLES:i.triangles+=a*(r/3);break;case t.LINES:i.lines+=a*(r/2);break;case t.LINE_STRIP:i.lines+=a*(r-1);break;case t.LINE_LOOP:i.lines+=a*r;break;case t.POINTS:i.points+=a*r;break;default:Fe("WebGLInfo: Unknown draw mode:",o);break}}function s(){i.calls=0,i.triangles=0,i.points=0,i.lines=0}return{memory:e,render:i,programs:null,autoReset:!0,reset:s,update:n}}function h_(t,e,i){let n=new WeakMap,s=new yt;function r(o,a,l){let c=o.morphTargetInfluences,h=a.morphAttributes.position||a.morphAttributes.normal||a.morphAttributes.color,d=h!==void 0?h.length:0,u=n.get(a);if(u===void 0||u.count!==d){let I=function(){v.dispose(),n.delete(a),a.removeEventListener("dispose",I)};u!==void 0&&u.texture.dispose();let f=a.morphAttributes.position!==void 0,g=a.morphAttributes.normal!==void 0,y=a.morphAttributes.color!==void 0,m=a.morphAttributes.position||[],p=a.morphAttributes.normal||[],x=a.morphAttributes.color||[],E=0;f===!0&&(E=1),g===!0&&(E=2),y===!0&&(E=3);let _=a.attributes.position.count*E,T=1;_>e.maxTextureSize&&(T=Math.ceil(_/e.maxTextureSize),_=e.maxTextureSize);let w=new Float32Array(_*T*4*d),v=new zr(w,_,T,d);v.type=$i,v.needsUpdate=!0;let S=E*4;for(let C=0;C<d;C++){let U=m[C],k=p[C],O=x[C],R=_*T*4*C;for(let F=0;F<U.count;F++){let X=F*S;f===!0&&(s.fromBufferAttribute(U,F),w[R+X+0]=s.x,w[R+X+1]=s.y,w[R+X+2]=s.z,w[R+X+3]=0),g===!0&&(s.fromBufferAttribute(k,F),w[R+X+4]=s.x,w[R+X+5]=s.y,w[R+X+6]=s.z,w[R+X+7]=0),y===!0&&(s.fromBufferAttribute(O,F),w[R+X+8]=s.x,w[R+X+9]=s.y,w[R+X+10]=s.z,w[R+X+11]=O.itemSize===4?s.w:1)}}u={count:d,texture:v,size:new oe(_,T)},n.set(a,u),a.addEventListener("dispose",I)}if(o.isInstancedMesh===!0&&o.morphTexture!==null)l.getUniforms().setValue(t,"morphTexture",o.morphTexture,i);else{let f=0;for(let y=0;y<c.length;y++)f+=c[y];let g=a.morphTargetsRelative?1:1-f;l.getUniforms().setValue(t,"morphTargetBaseInfluence",g),l.getUniforms().setValue(t,"morphTargetInfluences",c)}l.getUniforms().setValue(t,"morphTargetsTexture",u.texture,i),l.getUniforms().setValue(t,"morphTargetsTextureSize",u.size)}return{update:r}}function u_(t,e,i,n,s){let r=new WeakMap;function o(c){let h=s.render.frame,d=c.geometry,u=e.get(c,d);if(r.get(u)!==h&&(e.update(u),r.set(u,h)),c.isInstancedMesh&&(c.hasEventListener("dispose",l)===!1&&c.addEventListener("dispose",l),r.get(c)!==h&&(i.update(c.instanceMatrix,t.ARRAY_BUFFER),c.instanceColor!==null&&i.update(c.instanceColor,t.ARRAY_BUFFER),r.set(c,h))),c.isSkinnedMesh){let f=c.skeleton;r.get(f)!==h&&(f.update(),r.set(f,h))}return u}function a(){r=new WeakMap}function l(c){let h=c.target;h.removeEventListener("dispose",l),n.releaseStatesOfObject(h),i.remove(h.instanceMatrix),h.instanceColor!==null&&i.remove(h.instanceColor)}return{update:o,dispose:a}}var d_={[no]:"LINEAR_TONE_MAPPING",[so]:"REINHARD_TONE_MAPPING",[ro]:"CINEON_TONE_MAPPING",[En]:"ACES_FILMIC_TONE_MAPPING",[ao]:"AGX_TONE_MAPPING",[lo]:"NEUTRAL_TONE_MAPPING",[oo]:"CUSTOM_TONE_MAPPING"};function f_(t,e,i,n,s,r){let o=new Rt(e,i,{type:t,depthBuffer:s,stencilBuffer:r,samples:n?4:0,storeMultisampledDepthBuffer:!1,storeMultisampledStencilBuffer:!1,resolveDepthBuffer:!1,resolveStencilBuffer:!1}),a=null,l=null,c=null,h=new ft;h.setAttribute("position",new Ke([-1,3,0,-1,-1,0,3,-1,0],3)),h.setAttribute("uv",new Ke([0,2,0,0,2,0],2));let d=new sr({uniforms:{tDiffuse:{value:null}},vertexShader:`
			precision highp float;

			uniform mat4 modelViewMatrix;
			uniform mat4 projectionMatrix;

			attribute vec3 position;
			attribute vec2 uv;

			varying vec2 vUv;

			void main() {
				vUv = uv;
				gl_Position = projectionMatrix * modelViewMatrix * vec4( position, 1.0 );
			}`,fragmentShader:`
			precision highp float;

			uniform sampler2D tDiffuse;

			varying vec2 vUv;

			#include <tonemapping_pars_fragment>
			#include <colorspace_pars_fragment>

			void main() {
				gl_FragColor = texture2D( tDiffuse, vUv );

				#ifdef LINEAR_TONE_MAPPING
					gl_FragColor.rgb = LinearToneMapping( gl_FragColor.rgb );
				#elif defined( REINHARD_TONE_MAPPING )
					gl_FragColor.rgb = ReinhardToneMapping( gl_FragColor.rgb );
				#elif defined( CINEON_TONE_MAPPING )
					gl_FragColor.rgb = CineonToneMapping( gl_FragColor.rgb );
				#elif defined( ACES_FILMIC_TONE_MAPPING )
					gl_FragColor.rgb = ACESFilmicToneMapping( gl_FragColor.rgb );
				#elif defined( AGX_TONE_MAPPING )
					gl_FragColor.rgb = AgXToneMapping( gl_FragColor.rgb );
				#elif defined( NEUTRAL_TONE_MAPPING )
					gl_FragColor.rgb = NeutralToneMapping( gl_FragColor.rgb );
				#elif defined( CUSTOM_TONE_MAPPING )
					gl_FragColor.rgb = CustomToneMapping( gl_FragColor.rgb );
				#endif

				#ifdef SRGB_TRANSFER
					gl_FragColor = sRGBTransferOETF( gl_FragColor );
				#endif
			}`,depthTest:!1,depthWrite:!1}),u=new qe(h,d),f=new Ss(-1,1,1,-1,0,1),g=null,y=null,m=!1,p,x=null,E=[],_=!1;this.setSize=function(T,w){o.setSize(T,w),a!==null&&a.setSize(T,w),l!==null&&l.setSize(T,w);for(let v=0;v<E.length;v++){let S=E[v];S.setSize&&S.setSize(T,w)}},this.setEffects=function(T){E=T,_=E.length>0&&E[0].isRenderPass===!0;let w=o.width,v=o.height;E.length>0&&a===null&&(a=new Rt(w,v,{type:Ot,depthBuffer:!1,stencilBuffer:!1}),l=new Rt(w,v,{type:Ot,depthBuffer:!1,stencilBuffer:!1}));let S=s===!0&&E.some(I=>I.needsDepthTexture===!0);S!==(o.depthTexture!==null)&&(S===!0&&c===null&&(c=new wn(w,v),r===!0&&(c.format=An,c.type=As)),o.dispose(),o.depthTexture=S?c:null,o.resolveDepthBuffer=S,o.storeMultisampledDepthBuffer=S);for(let I=0;I<E.length;I++){let C=E[I];C.setSize&&C.setSize(w,v),S&&C.needsDepthTexture===!0&&C.setDepthTexture&&C.setDepthTexture(c)}},this.begin=function(T,w){if(m||T.toneMapping===Gi&&E.length===0)return!1;if(x=w,w!==null){let v=w.width,S=w.height;(o.width!==v||o.height!==S)&&this.setSize(v,S)}return _===!1&&T.setRenderTarget(o),p=T.toneMapping,T.toneMapping=Gi,!0},this.hasRenderPass=function(){return _},this.end=function(T,w){T.toneMapping=p,m=!0;let v=o,S=a;for(let I=0;I<E.length;I++){let C=E[I];C.enabled!==!1&&(C.render(T,S,v,w),C.needsSwap!==!1&&(v=S,S=S===a?l:a))}if(g!==T.outputColorSpace||y!==T.toneMapping){g=T.outputColorSpace,y=T.toneMapping,d.defines={},Ze.getTransfer(g)===ot&&(d.defines.SRGB_TRANSFER="");let I=d_[y];I&&(d.defines[I]=""),d.needsUpdate=!0}d.uniforms.tDiffuse.value=v.texture,T.setRenderTarget(x),T.render(u,f),x=null,m=!1},this.isCompositing=function(){return m},this.dispose=function(){o.dispose(),a!==null&&a.dispose(),l!==null&&l.dispose(),h.dispose(),d.dispose()}}var gf=new Zt,vf=new wn(1,1),yf=new Gr(1),xf=new zr,_f=new pa,bf=new Vr,Zd=[],jd=[],Kd=new Float32Array(16),$d=new Float32Array(9),Jd=new Float32Array(4);function vr(t,e,i){let n=t[0];if(n<=0||n>0)return t;let s=e*i,r=Zd[s];if(r===void 0&&(r=new Float32Array(s),Zd[s]=r),e!==0){n.toArray(r,0);for(let o=1,a=0;o!==e;++o)a+=i,t[o].toArray(r,a)}return r}function Bt(t,e){if(t.length!==e.length)return!1;for(let i=0,n=t.length;i<n;i++)if(t[i]!==e[i])return!1;return!0}function Ht(t,e){for(let i=0,n=e.length;i<n;i++)t[i]=e[i]}function El(t,e){let i=jd[e];i===void 0&&(i=new Int32Array(e),jd[e]=i);for(let n=0;n!==e;++n)i[n]=t.allocateTextureUnit();return i}function p_(t,e){let i=this.cache;i[0]!==e&&(t.uniform1f(this.addr,e),i[0]=e)}function m_(t,e){let i=this.cache;if(e.x!==void 0)(i[0]!==e.x||i[1]!==e.y)&&(t.uniform2f(this.addr,e.x,e.y),i[0]=e.x,i[1]=e.y);else{if(Bt(i,e))return;t.uniform2fv(this.addr,e),Ht(i,e)}}function g_(t,e){let i=this.cache;if(e.x!==void 0)(i[0]!==e.x||i[1]!==e.y||i[2]!==e.z)&&(t.uniform3f(this.addr,e.x,e.y,e.z),i[0]=e.x,i[1]=e.y,i[2]=e.z);else if(e.r!==void 0)(i[0]!==e.r||i[1]!==e.g||i[2]!==e.b)&&(t.uniform3f(this.addr,e.r,e.g,e.b),i[0]=e.r,i[1]=e.g,i[2]=e.b);else{if(Bt(i,e))return;t.uniform3fv(this.addr,e),Ht(i,e)}}function v_(t,e){let i=this.cache;if(e.x!==void 0)(i[0]!==e.x||i[1]!==e.y||i[2]!==e.z||i[3]!==e.w)&&(t.uniform4f(this.addr,e.x,e.y,e.z,e.w),i[0]=e.x,i[1]=e.y,i[2]=e.z,i[3]=e.w);else{if(Bt(i,e))return;t.uniform4fv(this.addr,e),Ht(i,e)}}function y_(t,e){let i=this.cache,n=e.elements;if(n===void 0){if(Bt(i,e))return;t.uniformMatrix2fv(this.addr,!1,e),Ht(i,e)}else{if(Bt(i,n))return;Jd.set(n),t.uniformMatrix2fv(this.addr,!1,Jd),Ht(i,n)}}function x_(t,e){let i=this.cache,n=e.elements;if(n===void 0){if(Bt(i,e))return;t.uniformMatrix3fv(this.addr,!1,e),Ht(i,e)}else{if(Bt(i,n))return;$d.set(n),t.uniformMatrix3fv(this.addr,!1,$d),Ht(i,n)}}function __(t,e){let i=this.cache,n=e.elements;if(n===void 0){if(Bt(i,e))return;t.uniformMatrix4fv(this.addr,!1,e),Ht(i,e)}else{if(Bt(i,n))return;Kd.set(n),t.uniformMatrix4fv(this.addr,!1,Kd),Ht(i,n)}}function b_(t,e){let i=this.cache;i[0]!==e&&(t.uniform1i(this.addr,e),i[0]=e)}function S_(t,e){let i=this.cache;if(e.x!==void 0)(i[0]!==e.x||i[1]!==e.y)&&(t.uniform2i(this.addr,e.x,e.y),i[0]=e.x,i[1]=e.y);else{if(Bt(i,e))return;t.uniform2iv(this.addr,e),Ht(i,e)}}function M_(t,e){let i=this.cache;if(e.x!==void 0)(i[0]!==e.x||i[1]!==e.y||i[2]!==e.z)&&(t.uniform3i(this.addr,e.x,e.y,e.z),i[0]=e.x,i[1]=e.y,i[2]=e.z);else{if(Bt(i,e))return;t.uniform3iv(this.addr,e),Ht(i,e)}}function w_(t,e){let i=this.cache;if(e.x!==void 0)(i[0]!==e.x||i[1]!==e.y||i[2]!==e.z||i[3]!==e.w)&&(t.uniform4i(this.addr,e.x,e.y,e.z,e.w),i[0]=e.x,i[1]=e.y,i[2]=e.z,i[3]=e.w);else{if(Bt(i,e))return;t.uniform4iv(this.addr,e),Ht(i,e)}}function T_(t,e){let i=this.cache;i[0]!==e&&(t.uniform1ui(this.addr,e),i[0]=e)}function E_(t,e){let i=this.cache;if(e.x!==void 0)(i[0]!==e.x||i[1]!==e.y)&&(t.uniform2ui(this.addr,e.x,e.y),i[0]=e.x,i[1]=e.y);else{if(Bt(i,e))return;t.uniform2uiv(this.addr,e),Ht(i,e)}}function A_(t,e){let i=this.cache;if(e.x!==void 0)(i[0]!==e.x||i[1]!==e.y||i[2]!==e.z)&&(t.uniform3ui(this.addr,e.x,e.y,e.z),i[0]=e.x,i[1]=e.y,i[2]=e.z);else{if(Bt(i,e))return;t.uniform3uiv(this.addr,e),Ht(i,e)}}function R_(t,e){let i=this.cache;if(e.x!==void 0)(i[0]!==e.x||i[1]!==e.y||i[2]!==e.z||i[3]!==e.w)&&(t.uniform4ui(this.addr,e.x,e.y,e.z,e.w),i[0]=e.x,i[1]=e.y,i[2]=e.z,i[3]=e.w);else{if(Bt(i,e))return;t.uniform4uiv(this.addr,e),Ht(i,e)}}function Al(t){return t.version===0&&(t.compareFunction=Gc,t.needsUpdate=!0),t}function C_(t,e,i){let n=this.cache,s=i.allocateTextureUnit();n[0]!==s&&(t.uniform1i(this.addr,s),n[0]=s);let r;this.type===t.SAMPLER_2D_SHADOW?r=Al(vf):r=gf,i.setTexture2D(e||r,s)}function P_(t,e,i){let n=this.cache,s=i.allocateTextureUnit();n[0]!==s&&(t.uniform1i(this.addr,s),n[0]=s),i.setTexture3D(e||_f,s)}function I_(t,e,i){let n=this.cache,s=i.allocateTextureUnit();n[0]!==s&&(t.uniform1i(this.addr,s),n[0]=s);let r;this.type===t.SAMPLER_CUBE_SHADOW?r=Al(yf):r=bf,i.setTextureCube(e||r,s)}function D_(t,e,i){let n=this.cache,s=i.allocateTextureUnit();n[0]!==s&&(t.uniform1i(this.addr,s),n[0]=s),i.setTexture2DArray(e||xf,s)}function L_(t){switch(t){case 5126:return p_;case 35664:return m_;case 35665:return g_;case 35666:return v_;case 35674:return y_;case 35675:return x_;case 35676:return __;case 5124:case 35670:return b_;case 35667:case 35671:return S_;case 35668:case 35672:return M_;case 35669:case 35673:return w_;case 5125:return T_;case 36294:return E_;case 36295:return A_;case 36296:return R_;case 35678:case 36198:case 36298:case 36306:case 35682:return C_;case 35679:case 36299:case 36307:return P_;case 35680:case 36300:case 36308:case 36293:return I_;case 36289:case 36303:case 36311:case 36292:return D_}}function U_(t,e){t.uniform1fv(this.addr,e)}function N_(t,e){let i=vr(e,this.size,2);t.uniform2fv(this.addr,i)}function k_(t,e){let i=vr(e,this.size,3);t.uniform3fv(this.addr,i)}function F_(t,e){let i=vr(e,this.size,4);t.uniform4fv(this.addr,i)}function z_(t,e){let i=vr(e,this.size,4);t.uniformMatrix2fv(this.addr,!1,i)}function O_(t,e){let i=vr(e,this.size,9);t.uniformMatrix3fv(this.addr,!1,i)}function B_(t,e){let i=vr(e,this.size,16);t.uniformMatrix4fv(this.addr,!1,i)}function H_(t,e){t.uniform1iv(this.addr,e)}function V_(t,e){t.uniform2iv(this.addr,e)}function G_(t,e){t.uniform3iv(this.addr,e)}function W_(t,e){t.uniform4iv(this.addr,e)}function X_(t,e){t.uniform1uiv(this.addr,e)}function q_(t,e){t.uniform2uiv(this.addr,e)}function Y_(t,e){t.uniform3uiv(this.addr,e)}function Z_(t,e){t.uniform4uiv(this.addr,e)}function j_(t,e,i){let n=this.cache,s=e.length,r=El(i,s);Bt(n,r)||(t.uniform1iv(this.addr,r),Ht(n,r));let o;this.type===t.SAMPLER_2D_SHADOW?o=Al(vf):o=gf;for(let a=0;a!==s;++a)i.setTexture2D(e[a]||o,r[a])}function K_(t,e,i){let n=this.cache,s=e.length,r=El(i,s);Bt(n,r)||(t.uniform1iv(this.addr,r),Ht(n,r));for(let o=0;o!==s;++o)i.setTexture3D(e[o]||_f,r[o])}function $_(t,e,i){let n=this.cache,s=e.length,r=El(i,s);Bt(n,r)||(t.uniform1iv(this.addr,r),Ht(n,r));let o;this.type===t.SAMPLER_CUBE_SHADOW?o=Al(yf):o=bf;for(let a=0;a!==s;++a)i.setTextureCube(e[a]||o,r[a])}function J_(t,e,i){let n=this.cache,s=e.length,r=El(i,s);Bt(n,r)||(t.uniform1iv(this.addr,r),Ht(n,r));for(let o=0;o!==s;++o)i.setTexture2DArray(e[o]||xf,r[o])}function Q_(t){switch(t){case 5126:return U_;case 35664:return N_;case 35665:return k_;case 35666:return F_;case 35674:return z_;case 35675:return O_;case 35676:return B_;case 5124:case 35670:return H_;case 35667:case 35671:return V_;case 35668:case 35672:return G_;case 35669:case 35673:return W_;case 5125:return X_;case 36294:return q_;case 36295:return Y_;case 36296:return Z_;case 35678:case 36198:case 36298:case 36306:case 35682:return j_;case 35679:case 36299:case 36307:return K_;case 35680:case 36300:case 36308:case 36293:return $_;case 36289:case 36303:case 36311:case 36292:return J_}}var th=class{constructor(e,i,n){this.id=e,this.addr=n,this.cache=[],this.type=i.type,this.setValue=L_(i.type)}},ih=class{constructor(e,i,n){this.id=e,this.addr=n,this.cache=[],this.type=i.type,this.size=i.size,this.setValue=Q_(i.type)}},nh=class{constructor(e){this.id=e,this.seq=[],this.map={}}setValue(e,i,n){let s=this.seq;for(let r=0,o=s.length;r!==o;++r){let a=s[r];a.setValue(e,i[a.id],n)}}},Qc=/(\w+)(\])?(\[|\.)?/g;function Qd(t,e){t.seq.push(e),t.map[e.id]=e}function eb(t,e,i){let n=t.name,s=n.length;for(Qc.lastIndex=0;;){let r=Qc.exec(n),o=Qc.lastIndex,a=r[1],l=r[2]==="]",c=r[3];if(l&&(a=a|0),c===void 0||c==="["&&o+2===s){Qd(i,c===void 0?new th(a,t,e):new ih(a,t,e));break}else{let d=i.map[a];d===void 0&&(d=new nh(a),Qd(i,d)),i=d}}}var gr=class{constructor(e,i){this.seq=[],this.map={};let n=e.getProgramParameter(i,e.ACTIVE_UNIFORMS);for(let o=0;o<n;++o){let a=e.getActiveUniform(i,o),l=e.getUniformLocation(i,a.name);eb(a,l,this)}let s=[],r=[];for(let o of this.seq)o.type===e.SAMPLER_2D_SHADOW||o.type===e.SAMPLER_CUBE_SHADOW||o.type===e.SAMPLER_2D_ARRAY_SHADOW?s.push(o):r.push(o);s.length>0&&(this.seq=s.concat(r))}setValue(e,i,n,s){let r=this.map[i];r!==void 0&&r.setValue(e,n,s)}setOptional(e,i,n){let s=i[n];s!==void 0&&this.setValue(e,n,s)}static upload(e,i,n,s){for(let r=0,o=i.length;r!==o;++r){let a=i[r],l=n[a.id];l.needsUpdate!==!1&&a.setValue(e,l.value,s)}}static seqWithValue(e,i){let n=[];for(let s=0,r=e.length;s!==r;++s){let o=e[s];o.id in i&&n.push(o)}return n}};function ef(t,e,i){let n=t.createShader(e);return t.shaderSource(n,i),t.compileShader(n),n}var tb=37297,ib=0;function nb(t,e){let i=t.split(`
`),n=[],s=Math.max(e-6,0),r=Math.min(e+6,i.length);for(let o=s;o<r;o++){let a=o+1;n.push(`${a===e?">":" "} ${a}: ${i[o]}`)}return n.join(`
`)}var tf=new Oe;function sb(t){Ze._getMatrix(tf,Ze.workingColorSpace,t);let e=`mat3( ${tf.elements.map(i=>i.toFixed(4))} )`;switch(Ze.getTransfer(t)){case kr:return[e,"LinearTransferOETF"];case ot:return[e,"sRGBTransferOETF"];default:return Ne("WebGLProgram: Unsupported color space: ",t),[e,"LinearTransferOETF"]}}function nf(t,e,i){let n=t.getShaderParameter(e,t.COMPILE_STATUS),r=(t.getShaderInfoLog(e)||"").trim();if(n&&r==="")return"";let o=/ERROR: 0:(\d+)/.exec(r);if(o){let a=parseInt(o[1]);return i.toUpperCase()+`

`+r+`

`+nb(t.getShaderSource(e),a)}else return r}function rb(t,e){let i=sb(e);return[`vec4 ${t}( vec4 value ) {`,`	return ${i[1]}( vec4( ${i[0]} * value.rgb, value.a ) );`,"}"].join(`
`)}var ob={[no]:"Linear",[so]:"Reinhard",[ro]:"Cineon",[En]:"ACESFilmic",[ao]:"AgX",[lo]:"Neutral",[oo]:"Custom"};function ab(t,e){let i=ob[e];return i===void 0?(Ne("WebGLProgram: Unsupported toneMapping:",e),"vec3 "+t+"( vec3 color ) { return LinearToneMapping( color ); }"):"vec3 "+t+"( vec3 color ) { return "+i+"ToneMapping( color ); }"}var Ml=new P;function lb(){Ze.getLuminanceCoefficients(Ml);let t=Ml.x.toFixed(4),e=Ml.y.toFixed(4),i=Ml.z.toFixed(4);return["float luminance( const in vec3 rgb ) {",`	const vec3 weights = vec3( ${t}, ${e}, ${i} );`,"	return dot( weights, rgb );","}"].join(`
`)}function cb(t){return[t.extensionClipCullDistance?"#extension GL_ANGLE_clip_cull_distance : require":"",t.extensionMultiDraw?"#extension GL_ANGLE_multi_draw : require":""].filter(xo).join(`
`)}function hb(t){let e=[];for(let i in t){let n=t[i];n!==!1&&e.push("#define "+i+" "+n)}return e.join(`
`)}function ub(t,e){let i={},n=t.getProgramParameter(e,t.ACTIVE_ATTRIBUTES);for(let s=0;s<n;s++){let r=t.getActiveAttrib(e,s),o=r.name,a=1;r.type===t.FLOAT_MAT2&&(a=2),r.type===t.FLOAT_MAT3&&(a=3),r.type===t.FLOAT_MAT4&&(a=4),i[o]={type:r.type,location:t.getAttribLocation(e,o),locationSize:a}}return i}function xo(t){return t!==""}function sf(t,e){let i=e.numSpotLightShadows+e.numSpotLightMaps-e.numSpotLightShadowsWithMaps;return t.replace(/NUM_SUN_LIGHTS/g,e.numSunLights).replace(/NUM_DIR_LIGHTS/g,e.numDirLights).replace(/NUM_SPOT_LIGHTS/g,e.numSpotLights).replace(/NUM_SPOT_LIGHT_MAPS/g,e.numSpotLightMaps).replace(/NUM_SPOT_LIGHT_COORDS/g,i).replace(/NUM_RECT_AREA_LIGHTS/g,e.numRectAreaLights).replace(/NUM_POINT_LIGHTS/g,e.numPointLights).replace(/NUM_HEMI_LIGHTS/g,e.numHemiLights).replace(/NUM_SUN_LIGHT_SHADOWS/g,e.numSunLightShadows).replace(/NUM_DIR_LIGHT_SHADOWS/g,e.numDirLightShadows).replace(/NUM_SPOT_LIGHT_SHADOWS_WITH_MAPS/g,e.numSpotLightShadowsWithMaps).replace(/NUM_SPOT_LIGHT_SHADOWS/g,e.numSpotLightShadows).replace(/NUM_POINT_LIGHT_SHADOWS/g,e.numPointLightShadows).replace(/NUM_LIGHT_PROBE_GRIDS/g,e.numLightProbeGrids)}function rf(t,e){return t.replace(/NUM_CLIPPING_PLANES/g,e.numClippingPlanes).replace(/UNION_CLIPPING_PLANES/g,e.numClippingPlanes-e.numClipIntersection)}var db=/^[ \t]*#include +<([\w\d./]+)>/gm;function sh(t){return t.replace(db,fb)}function fb(t,e){let i=Xe[e];if(i===void 0)throw new Error("THREE.WebGLProgram: Can not resolve #include <"+e+">");return sh(i)}var pb=/#pragma unroll_loop_start\s+for\s*\(\s*int\s+i\s*=\s*(\d+)\s*;\s*i\s*<\s*(\d+)\s*;\s*i\s*\+\+\s*\)\s*{([\s\S]+?)}\s+#pragma unroll_loop_end/g;function of(t){return t.replace(pb,mb)}function mb(t,e,i,n){let s="";for(let r=parseInt(e);r<parseInt(i);r++)s+=n.replace(/\[\s*i\s*\]/g,"[ "+r+" ]").replace(/UNROLLED_LOOP_INDEX/g,r);return s}function af(t){let e=`precision ${t.precision} float;
	precision ${t.precision} int;
	precision ${t.precision} sampler2D;
	precision ${t.precision} samplerCube;
	precision ${t.precision} sampler3D;
	precision ${t.precision} sampler2DArray;
	precision ${t.precision} sampler2DShadow;
	precision ${t.precision} samplerCubeShadow;
	precision ${t.precision} sampler2DArrayShadow;
	precision ${t.precision} isampler2D;
	precision ${t.precision} isampler3D;
	precision ${t.precision} isamplerCube;
	precision ${t.precision} isampler2DArray;
	precision ${t.precision} usampler2D;
	precision ${t.precision} usampler3D;
	precision ${t.precision} usamplerCube;
	precision ${t.precision} usampler2DArray;
	`;return t.precision==="highp"?e+=`
#define HIGH_PRECISION`:t.precision==="mediump"?e+=`
#define MEDIUM_PRECISION`:t.precision==="lowp"&&(e+=`
#define LOW_PRECISION`),e}var gb={[io]:"SHADOWMAP_TYPE_PCF",[hr]:"SHADOWMAP_TYPE_VSM"};function vb(t){return gb[t.shadowMapType]||"SHADOWMAP_TYPE_BASIC"}var yb={[dr]:"ENVMAP_MODE_REFRACTION"};function xb(t){return t.envMap===!1?"ENVMAP_MODE_REFLECTION":yb[t.envMapMode]||"ENVMAP_MODE_REFLECTION"}var _b={[Dc]:"ENVMAP_BLENDING_MULTIPLY",[Td]:"ENVMAP_BLENDING_MIX",[Ed]:"ENVMAP_BLENDING_ADD"};function bb(t){return t.envMap===!1?"ENVMAP_BLENDING_NONE":_b[t.combine]||"ENVMAP_BLENDING_NONE"}function Sb(t,e,i,n){let s=t.getContext(),r=i.defines,o=i.vertexShader,a=i.fragmentShader,l=vb(i),c=i.envMapPMREM===!0?"ENVMAP_TYPE_PMREM":"ENVMAP_TYPE_CUBE",h=xb(i),d=bb(i),u=cb(i),f=hb(r),g=s.createProgram(),y,m,p=i.glslVersion?"#version "+i.glslVersion+`
`:"";i.isRawShaderMaterial?(y=["#define SHADER_TYPE "+i.shaderType,"#define SHADER_NAME "+i.shaderName,f].filter(xo).join(`
`),y.length>0&&(y+=`
`),m=["#define SHADER_TYPE "+i.shaderType,"#define SHADER_NAME "+i.shaderName,f].filter(xo).join(`
`),m.length>0&&(m+=`
`)):(y=[af(i),"#define SHADER_TYPE "+i.shaderType,"#define SHADER_NAME "+i.shaderName,f,i.extensionClipCullDistance?"#define USE_CLIP_DISTANCE":"",i.batching?"#define USE_BATCHING":"",i.batchingColor?"#define USE_BATCHING_COLOR":"",i.instancing?"#define USE_INSTANCING":"",i.instancingColor?"#define USE_INSTANCING_COLOR":"",i.instancingMorph?"#define USE_INSTANCING_MORPH":"",i.useFog&&i.fog?"#define USE_FOG":"",i.useFog&&i.fogExp2?"#define FOG_EXP2":"",i.map?"#define USE_MAP":"",i.envMap?"#define USE_ENVMAP":"",i.envMap?"#define "+h:"",i.lightMap?"#define USE_LIGHTMAP":"",i.aoMap?"#define USE_AOMAP":"",i.bumpMap?"#define USE_BUMPMAP":"",i.normalMap?"#define USE_NORMALMAP":"",i.normalMapObjectSpace?"#define USE_NORMALMAP_OBJECTSPACE":"",i.normalMapTangentSpace?"#define USE_NORMALMAP_TANGENTSPACE":"",i.displacementMap?"#define USE_DISPLACEMENTMAP":"",i.emissiveMap?"#define USE_EMISSIVEMAP":"",i.anisotropy?"#define USE_ANISOTROPY":"",i.anisotropyMap?"#define USE_ANISOTROPYMAP":"",i.clearcoatMap?"#define USE_CLEARCOATMAP":"",i.clearcoatRoughnessMap?"#define USE_CLEARCOAT_ROUGHNESSMAP":"",i.clearcoatNormalMap?"#define USE_CLEARCOAT_NORMALMAP":"",i.diffuseRoughnessMap?"#define USE_DIFFUSE_ROUGHNESSMAP":"",i.iridescenceMap?"#define USE_IRIDESCENCEMAP":"",i.iridescenceThicknessMap?"#define USE_IRIDESCENCE_THICKNESSMAP":"",i.specularMap?"#define USE_SPECULARMAP":"",i.specularColorMap?"#define USE_SPECULAR_COLORMAP":"",i.specularIntensityMap?"#define USE_SPECULAR_INTENSITYMAP":"",i.roughnessMap?"#define USE_ROUGHNESSMAP":"",i.metalnessMap?"#define USE_METALNESSMAP":"",i.alphaMap?"#define USE_ALPHAMAP":"",i.alphaHash?"#define USE_ALPHAHASH":"",i.transmission?"#define USE_TRANSMISSION":"",i.transmissionMap?"#define USE_TRANSMISSIONMAP":"",i.thicknessMap?"#define USE_THICKNESSMAP":"",i.sheenColorMap?"#define USE_SHEEN_COLORMAP":"",i.sheenRoughnessMap?"#define USE_SHEEN_ROUGHNESSMAP":"",i.mapUv?"#define MAP_UV "+i.mapUv:"",i.alphaMapUv?"#define ALPHAMAP_UV "+i.alphaMapUv:"",i.lightMapUv?"#define LIGHTMAP_UV "+i.lightMapUv:"",i.aoMapUv?"#define AOMAP_UV "+i.aoMapUv:"",i.emissiveMapUv?"#define EMISSIVEMAP_UV "+i.emissiveMapUv:"",i.bumpMapUv?"#define BUMPMAP_UV "+i.bumpMapUv:"",i.normalMapUv?"#define NORMALMAP_UV "+i.normalMapUv:"",i.displacementMapUv?"#define DISPLACEMENTMAP_UV "+i.displacementMapUv:"",i.metalnessMapUv?"#define METALNESSMAP_UV "+i.metalnessMapUv:"",i.roughnessMapUv?"#define ROUGHNESSMAP_UV "+i.roughnessMapUv:"",i.anisotropyMapUv?"#define ANISOTROPYMAP_UV "+i.anisotropyMapUv:"",i.clearcoatMapUv?"#define CLEARCOATMAP_UV "+i.clearcoatMapUv:"",i.clearcoatNormalMapUv?"#define CLEARCOAT_NORMALMAP_UV "+i.clearcoatNormalMapUv:"",i.clearcoatRoughnessMapUv?"#define CLEARCOAT_ROUGHNESSMAP_UV "+i.clearcoatRoughnessMapUv:"",i.diffuseRoughnessMapUv?"#define DIFFUSE_ROUGHNESSMAP_UV "+i.diffuseRoughnessMapUv:"",i.iridescenceMapUv?"#define IRIDESCENCEMAP_UV "+i.iridescenceMapUv:"",i.iridescenceThicknessMapUv?"#define IRIDESCENCE_THICKNESSMAP_UV "+i.iridescenceThicknessMapUv:"",i.sheenColorMapUv?"#define SHEEN_COLORMAP_UV "+i.sheenColorMapUv:"",i.sheenRoughnessMapUv?"#define SHEEN_ROUGHNESSMAP_UV "+i.sheenRoughnessMapUv:"",i.specularMapUv?"#define SPECULARMAP_UV "+i.specularMapUv:"",i.specularColorMapUv?"#define SPECULAR_COLORMAP_UV "+i.specularColorMapUv:"",i.specularIntensityMapUv?"#define SPECULAR_INTENSITYMAP_UV "+i.specularIntensityMapUv:"",i.transmissionMapUv?"#define TRANSMISSIONMAP_UV "+i.transmissionMapUv:"",i.thicknessMapUv?"#define THICKNESSMAP_UV "+i.thicknessMapUv:"",i.vertexTangents&&i.flatShading===!1?"#define USE_TANGENT":"",i.vertexNormals?"#define HAS_NORMAL":"",i.vertexColors?"#define USE_COLOR":"",i.vertexAlphas?"#define USE_COLOR_ALPHA":"",i.vertexUv1s?"#define USE_UV1":"",i.vertexUv2s?"#define USE_UV2":"",i.vertexUv3s?"#define USE_UV3":"",i.pointsUvs?"#define USE_POINTS_UV":"",i.flatShading?"#define FLAT_SHADED":"",i.skinning?"#define USE_SKINNING":"",i.morphTargets?"#define USE_MORPHTARGETS":"",i.morphNormals&&i.flatShading===!1?"#define USE_MORPHNORMALS":"",i.morphColors?"#define USE_MORPHCOLORS":"",i.morphTargetsCount>0?"#define MORPHTARGETS_TEXTURE_STRIDE "+i.morphTextureStride:"",i.morphTargetsCount>0?"#define MORPHTARGETS_COUNT "+i.morphTargetsCount:"",i.doubleSided?"#define DOUBLE_SIDED":"",i.flipSided?"#define FLIP_SIDED":"",i.shadowMapEnabled?"#define USE_SHADOWMAP":"",i.shadowMapEnabled?"#define "+l:"",i.sizeAttenuation?"#define USE_SIZEATTENUATION":"",i.numLightProbes>0?"#define USE_LIGHT_PROBES":"",i.logarithmicDepthBuffer?"#define USE_LOGARITHMIC_DEPTH_BUFFER":"",i.reversedDepthBuffer?"#define USE_REVERSED_DEPTH_BUFFER":"","uniform mat4 modelMatrix;","uniform mat4 modelViewMatrix;","uniform mat4 projectionMatrix;","uniform mat4 viewMatrix;","uniform mat3 normalMatrix;","uniform vec3 cameraPosition;","uniform bool isOrthographic;","#ifdef USE_INSTANCING","	attribute mat4 instanceMatrix;","#endif","#ifdef USE_INSTANCING_COLOR","	attribute vec3 instanceColor;","#endif","#ifdef USE_INSTANCING_MORPH","	uniform sampler2D morphTexture;","#endif","attribute vec3 position;","attribute vec3 normal;","attribute vec2 uv;","#ifdef USE_UV1","	attribute vec2 uv1;","#endif","#ifdef USE_UV2","	attribute vec2 uv2;","#endif","#ifdef USE_UV3","	attribute vec2 uv3;","#endif","#ifdef USE_TANGENT","	attribute vec4 tangent;","#endif","#if defined( USE_COLOR_ALPHA )","	attribute vec4 color;","#elif defined( USE_COLOR )","	attribute vec3 color;","#endif","#ifdef USE_SKINNING","	attribute vec4 skinIndex;","	attribute vec4 skinWeight;","#endif",`
`].filter(xo).join(`
`),m=[af(i),"#define SHADER_TYPE "+i.shaderType,"#define SHADER_NAME "+i.shaderName,f,i.useFog&&i.fog?"#define USE_FOG":"",i.useFog&&i.fogExp2?"#define FOG_EXP2":"",i.alphaToCoverage?"#define ALPHA_TO_COVERAGE":"",i.map?"#define USE_MAP":"",i.matcap?"#define USE_MATCAP":"",i.envMap?"#define USE_ENVMAP":"",i.envMap?"#define "+c:"",i.envMap?"#define "+h:"",i.envMap?"#define "+d:"",i.envMapPMREM?"#define ENVMAP_MAX_LOD "+i.envMapMaxLod+".0":"",i.envMapPMREM?"#define ENVMAP_SIZE "+i.envMapSize+".0":"",i.lightMap?"#define USE_LIGHTMAP":"",i.aoMap?"#define USE_AOMAP":"",i.bumpMap?"#define USE_BUMPMAP":"",i.normalMap?"#define USE_NORMALMAP":"",i.normalMapObjectSpace?"#define USE_NORMALMAP_OBJECTSPACE":"",i.normalMapTangentSpace?"#define USE_NORMALMAP_TANGENTSPACE":"",i.packedNormalMap?"#define USE_PACKED_NORMALMAP":"",i.emissiveMap?"#define USE_EMISSIVEMAP":"",i.anisotropy?"#define USE_ANISOTROPY":"",i.anisotropyMap?"#define USE_ANISOTROPYMAP":"",i.clearcoat?"#define USE_CLEARCOAT":"",i.clearcoatMap?"#define USE_CLEARCOATMAP":"",i.clearcoatRoughnessMap?"#define USE_CLEARCOAT_ROUGHNESSMAP":"",i.clearcoatNormalMap?"#define USE_CLEARCOAT_NORMALMAP":"",i.diffuseRoughness?"#define USE_DIFFUSE_ROUGHNESS":"",i.diffuseRoughnessMap?"#define USE_DIFFUSE_ROUGHNESSMAP":"",i.dispersion?"#define USE_DISPERSION":"",i.retroreflection?"#define USE_RETROREFLECTION":"",i.iridescence?"#define USE_IRIDESCENCE":"",i.iridescenceMap?"#define USE_IRIDESCENCEMAP":"",i.iridescenceThicknessMap?"#define USE_IRIDESCENCE_THICKNESSMAP":"",i.specularMap?"#define USE_SPECULARMAP":"",i.specularColorMap?"#define USE_SPECULAR_COLORMAP":"",i.specularIntensityMap?"#define USE_SPECULAR_INTENSITYMAP":"",i.roughnessMap?"#define USE_ROUGHNESSMAP":"",i.metalnessMap?"#define USE_METALNESSMAP":"",i.alphaMap?"#define USE_ALPHAMAP":"",i.alphaTest?"#define USE_ALPHATEST":"",i.alphaHash?"#define USE_ALPHAHASH":"",i.sheen?"#define USE_SHEEN":"",i.sheenColorMap?"#define USE_SHEEN_COLORMAP":"",i.sheenRoughnessMap?"#define USE_SHEEN_ROUGHNESSMAP":"",i.transmission?"#define USE_TRANSMISSION":"",i.transmissionMap?"#define USE_TRANSMISSIONMAP":"",i.thicknessMap?"#define USE_THICKNESSMAP":"",i.vertexTangents&&i.flatShading===!1?"#define USE_TANGENT":"",i.vertexColors||i.instancingColor?"#define USE_COLOR":"",i.vertexAlphas||i.batchingColor?"#define USE_COLOR_ALPHA":"",i.vertexUv1s?"#define USE_UV1":"",i.vertexUv2s?"#define USE_UV2":"",i.vertexUv3s?"#define USE_UV3":"",i.pointsUvs?"#define USE_POINTS_UV":"",i.gradientMap?"#define USE_GRADIENTMAP":"",i.flatShading?"#define FLAT_SHADED":"",i.doubleSided?"#define DOUBLE_SIDED":"",i.flipSided?"#define FLIP_SIDED":"",i.shadowMapEnabled?"#define USE_SHADOWMAP":"",i.shadowMapEnabled?"#define "+l:"",i.premultipliedAlpha?"#define PREMULTIPLIED_ALPHA":"",i.numLightProbes>0?"#define USE_LIGHT_PROBES":"",i.decodeVideoTexture?"#define DECODE_VIDEO_TEXTURE":"",i.decodeVideoTextureEmissive?"#define DECODE_VIDEO_TEXTURE_EMISSIVE":"",i.logarithmicDepthBuffer?"#define USE_LOGARITHMIC_DEPTH_BUFFER":"",i.reversedDepthBuffer?"#define USE_REVERSED_DEPTH_BUFFER":"","uniform mat4 viewMatrix;","uniform vec3 cameraPosition;","uniform bool isOrthographic;",i.toneMapping!==Gi?"#define TONE_MAPPING":"",i.toneMapping!==Gi?Xe.tonemapping_pars_fragment:"",i.toneMapping!==Gi?ab("toneMapping",i.toneMapping):"",i.dithering?"#define DITHERING":"",i.opaque?"#define OPAQUE":"",Xe.colorspace_pars_fragment,rb("linearToOutputTexel",i.outputColorSpace),lb(),i.useDepthPacking?"#define DEPTH_PACKING "+i.depthPacking:"",`
`].filter(xo).join(`
`)),o=sh(o),o=sf(o,i),o=rf(o,i),a=sh(a),a=sf(a,i),a=rf(a,i),o=of(o),a=of(a),i.isRawShaderMaterial!==!0&&(p=`#version 300 es
`,y=[u,"#define attribute in","#define varying out","#define texture2D texture"].join(`
`)+`
`+y,m=["#define varying in",i.glslVersion===Wc?"":"layout(location = 0) out highp vec4 pc_fragColor;",i.glslVersion===Wc?"":"#define gl_FragColor pc_fragColor","#define gl_FragDepthEXT gl_FragDepth","#define texture2D texture","#define textureCube texture","#define texture2DProj textureProj","#define texture2DLodEXT textureLod","#define texture2DProjLodEXT textureProjLod","#define textureCubeLodEXT textureLod","#define texture2DGradEXT textureGrad","#define texture2DProjGradEXT textureProjGrad","#define textureCubeGradEXT textureGrad"].join(`
`)+`
`+m);let x=p+y+o,E=p+m+a,_=ef(s,s.VERTEX_SHADER,x),T=ef(s,s.FRAGMENT_SHADER,E);s.attachShader(g,_),s.attachShader(g,T),i.index0AttributeName!==void 0?s.bindAttribLocation(g,0,i.index0AttributeName):i.hasPositionAttribute===!0&&s.bindAttribLocation(g,0,"position"),s.linkProgram(g);function w(C){if(t.debug.checkShaderErrors){let U=s.getProgramInfoLog(g)||"",k=s.getShaderInfoLog(_)||"",O=s.getShaderInfoLog(T)||"",R=U.trim(),F=k.trim(),X=O.trim(),H=!0,te=!0;if(s.getProgramParameter(g,s.LINK_STATUS)===!1)if(H=!1,typeof t.debug.onShaderError=="function")t.debug.onShaderError(s,g,_,T);else{let q=nf(s,_,"vertex"),J=nf(s,T,"fragment");Fe("WebGLProgram: Shader Error "+s.getError()+" - VALIDATE_STATUS "+s.getProgramParameter(g,s.VALIDATE_STATUS)+`

Material Name: `+C.name+`
Material Type: `+C.type+`

Program Info Log: `+R+`
`+q+`
`+J)}else R!==""?Ne("WebGLProgram: Program Info Log:",R):(F===""||X==="")&&(te=!1);te&&(C.diagnostics={runnable:H,programLog:R,vertexShader:{log:F,prefix:y},fragmentShader:{log:X,prefix:m}})}s.deleteShader(_),s.deleteShader(T),v=new gr(s,g),S=ub(s,g)}let v;this.getUniforms=function(){return v===void 0&&w(this),v};let S;this.getAttributes=function(){return S===void 0&&w(this),S};let I=i.rendererExtensionParallelShaderCompile===!1;return this.isReady=function(){return I===!1&&(I=s.getProgramParameter(g,tb)),I},this.destroy=function(){n.releaseStatesOfProgram(this),s.deleteProgram(g),this.program=void 0},this.type=i.shaderType,this.name=i.shaderName,this.id=ib++,this.cacheKey=e,this.usedTimes=1,this.program=g,this.vertexShader=_,this.fragmentShader=T,this}var Mb=0,rh=class{constructor(){this.shaderCache=new Map,this.materialCache=new Map}update(e,i,n){let s=this._getShaderCacheForMaterial(e);return s.has(i)===!1&&(s.add(i),i.usedTimes++),s.has(n)===!1&&(s.add(n),n.usedTimes++),this}remove(e){let i=this.materialCache.get(e);for(let n of i)n.usedTimes--,n.usedTimes===0&&this.shaderCache.delete(n.code);return this.materialCache.delete(e),this}getVertexShaderStage(e){return this._getShaderStage(e.vertexShader)}getFragmentShaderStage(e){return this._getShaderStage(e.fragmentShader)}dispose(){this.shaderCache.clear(),this.materialCache.clear()}_getShaderCacheForMaterial(e){let i=this.materialCache,n=i.get(e);return n===void 0&&(n=new Set,i.set(e,n)),n}_getShaderStage(e){let i=this.shaderCache,n=i.get(e);return n===void 0&&(n=new oh(e),i.set(e,n)),n}},oh=class{constructor(e){this.id=Mb++,this.code=e,this.usedTimes=0}};function wb(t){return t===es||t===mo||t===go}function Tb(t,e,i,n,s,r){let o=new tr,a=new rh,l=new Set,c=[],h=new Map,d=n.logarithmicDepthBuffer,u={MeshDepthMaterial:"depth",MeshDistanceMaterial:"distance",MeshNormalMaterial:"normal",MeshBasicMaterial:"basic",MeshLambertMaterial:"lambert",MeshPhongMaterial:"phong",MeshToonMaterial:"toon",MeshStandardMaterial:"physical",MeshPhysicalMaterial:"physical",MeshMatcapMaterial:"matcap",LineBasicMaterial:"basic",LineDashedMaterial:"dashed",PointsMaterial:"points",ShadowMaterial:"shadow",SpriteMaterial:"sprite"};function f(v){return l.add(v),v===0?"uv":`uv${v}`}function g(v,S,I,C,U,k){let O=C.fog,R=U.geometry,F=v.isMeshStandardMaterial||v.isMeshLambertMaterial||v.isMeshPhongMaterial?C.environment:null,X=v.isMeshStandardMaterial||v.isMeshLambertMaterial&&!v.envMap||v.isMeshPhongMaterial&&!v.envMap,H=e.get(v.envMap||F,X),te=u[v.type],q=n.precision;v.precision!==null&&(q=n.getMaxPrecision(v.precision),q!==v.precision&&Ne("WebGLProgram.getParameters:",v.precision,"not supported, using",q,"instead."));let J=R.morphAttributes.position||R.morphAttributes.normal||R.morphAttributes.color,ie=J!==void 0?J.length:0,Me=0;R.morphAttributes.position!==void 0&&(Me=1),R.morphAttributes.normal!==void 0&&(Me=2),R.morphAttributes.color!==void 0&&(Me=3);let Pe,Z,ae,ye;if(te){let _e=on[te];Pe=_e.vertexShader,Z=_e.fragmentShader}else{Pe=v.vertexShader,Z=v.fragmentShader;let _e=a.getVertexShaderStage(v),pt=a.getFragmentShaderStage(v);a.update(v,_e,pt),ae=_e.id,ye=pt.id}let xe=t.getRenderTarget(),se=t.state.buffers.depth.getReversed(),Te=U.isInstancedMesh===!0,ze=U.isBatchedMesh===!0,Le=!!v.map,nt=!!v.matcap,ut=!!H,Ye=ut&&H.isPMREMTexture===!0,Dt=!!v.aoMap,Et=!!v.lightMap,ii=!!v.bumpMap&&v.wireframe===!1,_t=!!v.normalMap,Bi=!!v.displacementMap,At=!!v.emissiveMap,di=!!v.metalnessMap,Ft=!!v.roughnessMap,fi=v.anisotropy>0,z=v.clearcoat>0,wi=v.diffuseRoughness>0,st=v.dispersion>0,lt=v.retroreflectivity>0,pe=v.iridescence>0,bt=v.sheen>0,De=v.transmission>0,ke=fi&&!!v.anisotropyMap,A=z&&!!v.clearcoatMap,b=z&&!!v.clearcoatNormalMap,B=z&&!!v.clearcoatRoughnessMap,ne=wi&&!!v.diffuseRoughnessMap,ee=pe&&!!v.iridescenceMap,ce=pe&&!!v.iridescenceThicknessMap,ue=bt&&!!v.sheenColorMap,K=bt&&!!v.sheenRoughnessMap,$=!!v.specularMap,de=!!v.specularColorMap,D=!!v.specularIntensityMap,Q=De&&!!v.transmissionMap,j=De&&!!v.thicknessMap,fe=!!v.gradientMap,le=!!v.alphaMap,he=v.alphaTest>0,Ie=!!v.alphaHash,We=!!v.extensions,re=Gi;v.toneMapped&&(xe===null||xe.isXRRenderTarget===!0)&&(re=t.toneMapping);let Ue=Ye?H.isCompressedCubeTexture?H.image[0].mipmaps:H.mipmaps:null,Ge={shaderID:te,shaderType:v.type,shaderName:v.name,vertexShader:Pe,fragmentShader:Z,defines:v.defines,customVertexShaderID:ae,customFragmentShaderID:ye,isRawShaderMaterial:v.isRawShaderMaterial===!0,glslVersion:v.glslVersion,precision:q,batching:ze,batchingColor:ze&&U._colorsTexture!==null,instancing:Te,instancingColor:Te&&U.instanceColor!==null,instancingMorph:Te&&U.morphTexture!==null,outputColorSpace:xe===null?t.outputColorSpace:xe.isXRRenderTarget===!0?xe.texture.colorSpace:Ze.workingColorSpace,alphaToCoverage:!!v.alphaToCoverage,map:Le,matcap:nt,envMap:ut,envMapMode:ut&&H.mapping,envMapPMREM:Ye,envMapMaxLod:Ye?Ue.length-1:null,envMapSize:Ye?Ue[0].width:null,aoMap:Dt,lightMap:Et,bumpMap:ii,normalMap:_t,displacementMap:Bi,emissiveMap:At,normalMapObjectSpace:_t&&v.normalMapType===Rd,normalMapTangentSpace:_t&&v.normalMapType===Bc,packedNormalMap:_t&&v.normalMapType===Bc&&wb(v.normalMap.format),metalnessMap:di,roughnessMap:Ft,anisotropy:fi,anisotropyMap:ke,clearcoat:z,clearcoatMap:A,clearcoatNormalMap:b,clearcoatRoughnessMap:B,diffuseRoughness:wi,diffuseRoughnessMap:ne,dispersion:st,retroreflection:lt,iridescence:pe,iridescenceMap:ee,iridescenceThicknessMap:ce,sheen:bt,sheenColorMap:ue,sheenRoughnessMap:K,specularMap:$,specularColorMap:de,specularIntensityMap:D,transmission:De,transmissionMap:Q,thicknessMap:j,gradientMap:fe,opaque:v.transparent===!1&&v.blending===ur&&v.alphaToCoverage===!1,alphaMap:le,alphaTest:he,alphaHash:Ie,combine:v.combine,mapUv:Le&&f(v.map.channel),aoMapUv:Dt&&f(v.aoMap.channel),lightMapUv:Et&&f(v.lightMap.channel),bumpMapUv:ii&&f(v.bumpMap.channel),normalMapUv:_t&&f(v.normalMap.channel),displacementMapUv:Bi&&f(v.displacementMap.channel),emissiveMapUv:At&&f(v.emissiveMap.channel),metalnessMapUv:di&&f(v.metalnessMap.channel),roughnessMapUv:Ft&&f(v.roughnessMap.channel),anisotropyMapUv:ke&&f(v.anisotropyMap.channel),clearcoatMapUv:A&&f(v.clearcoatMap.channel),clearcoatNormalMapUv:b&&f(v.clearcoatNormalMap.channel),clearcoatRoughnessMapUv:B&&f(v.clearcoatRoughnessMap.channel),diffuseRoughnessMapUv:ne&&f(v.diffuseRoughnessMap.channel),iridescenceMapUv:ee&&f(v.iridescenceMap.channel),iridescenceThicknessMapUv:ce&&f(v.iridescenceThicknessMap.channel),sheenColorMapUv:ue&&f(v.sheenColorMap.channel),sheenRoughnessMapUv:K&&f(v.sheenRoughnessMap.channel),specularMapUv:$&&f(v.specularMap.channel),specularColorMapUv:de&&f(v.specularColorMap.channel),specularIntensityMapUv:D&&f(v.specularIntensityMap.channel),transmissionMapUv:Q&&f(v.transmissionMap.channel),thicknessMapUv:j&&f(v.thicknessMap.channel),alphaMapUv:le&&f(v.alphaMap.channel),vertexTangents:!!R.attributes.tangent&&(_t||fi),vertexNormals:!!R.attributes.normal,vertexColors:v.vertexColors,vertexAlphas:v.vertexColors===!0&&!!R.attributes.color&&R.attributes.color.itemSize===4,pointsUvs:U.isPoints===!0&&!!R.attributes.uv&&(Le||le),fog:!!O,useFog:v.fog===!0,fogExp2:!!O&&O.isFogExp2,flatShading:v.wireframe===!1&&(v.flatShading===!0||R.attributes.normal===void 0&&_t===!1&&(v.isMeshLambertMaterial||v.isMeshPhongMaterial||v.isMeshStandardMaterial||v.isMeshPhysicalMaterial)),sizeAttenuation:v.sizeAttenuation===!0,logarithmicDepthBuffer:d,reversedDepthBuffer:se,skinning:U.isSkinnedMesh===!0,hasPositionAttribute:R.attributes.position!==void 0,morphTargets:R.morphAttributes.position!==void 0,morphNormals:R.morphAttributes.normal!==void 0,morphColors:R.morphAttributes.color!==void 0,morphTargetsCount:ie,morphTextureStride:Me,numSunLights:S.sun.length,numDirLights:S.directional.length,numPointLights:S.point.length,numSpotLights:S.spot.length,numSpotLightMaps:S.spotLightMap.length,numRectAreaLights:S.rectArea.length,numHemiLights:S.hemi.length,numSunLightShadows:S.sunShadowMap.length,numDirLightShadows:S.directionalShadowMap.length,numPointLightShadows:S.pointShadowMap.length,numSpotLightShadows:S.spotShadowMap.length,numSpotLightShadowsWithMaps:S.numSpotLightShadowsWithMaps,numLightProbes:S.numLightProbes,numLightProbeGrids:k.filter(_e=>_e.texture!==null).length,numClippingPlanes:r.numPlanes,numClipIntersection:r.numIntersection,dithering:v.dithering,shadowMapEnabled:t.shadowMap.enabled&&I.length>0,shadowMapType:t.shadowMap.type,toneMapping:re,decodeVideoTexture:Le&&v.map.isVideoTexture===!0&&Ze.getTransfer(v.map.colorSpace)===ot,decodeVideoTextureEmissive:At&&v.emissiveMap.isVideoTexture===!0&&Ze.getTransfer(v.emissiveMap.colorSpace)===ot,premultipliedAlpha:v.premultipliedAlpha,doubleSided:v.side===jt,flipSided:v.side===ei,useDepthPacking:v.depthPacking>=0,depthPacking:v.depthPacking||0,index0AttributeName:v.index0AttributeName,extensionClipCullDistance:We&&v.extensions.clipCullDistance===!0&&i.has("WEBGL_clip_cull_distance"),extensionMultiDraw:(We&&v.extensions.multiDraw===!0||ze)&&i.has("WEBGL_multi_draw"),rendererExtensionParallelShaderCompile:i.has("KHR_parallel_shader_compile"),customProgramCacheKey:v.customProgramCacheKey()};return Ge.vertexUv1s=l.has(1),Ge.vertexUv2s=l.has(2),Ge.vertexUv3s=l.has(3),l.clear(),Ge}function y(v){let S=[];if(v.shaderID?S.push(v.shaderID):(S.push(v.customVertexShaderID),S.push(v.customFragmentShaderID)),v.defines!==void 0)for(let I in v.defines)S.push(I),S.push(v.defines[I]);return v.isRawShaderMaterial===!1&&(m(S,v),p(S,v),S.push(t.outputColorSpace)),S.push(v.customProgramCacheKey),S.join()}function m(v,S){v.push(S.precision),v.push(S.outputColorSpace),v.push(S.envMapMode),v.push(S.envMapPMREM),v.push(S.envMapMaxLod),v.push(S.envMapSize),v.push(S.mapUv),v.push(S.alphaMapUv),v.push(S.lightMapUv),v.push(S.aoMapUv),v.push(S.bumpMapUv),v.push(S.normalMapUv),v.push(S.displacementMapUv),v.push(S.emissiveMapUv),v.push(S.metalnessMapUv),v.push(S.roughnessMapUv),v.push(S.anisotropyMapUv),v.push(S.clearcoatMapUv),v.push(S.clearcoatNormalMapUv),v.push(S.clearcoatRoughnessMapUv),v.push(S.diffuseRoughnessMapUv),v.push(S.iridescenceMapUv),v.push(S.iridescenceThicknessMapUv),v.push(S.sheenColorMapUv),v.push(S.sheenRoughnessMapUv),v.push(S.specularMapUv),v.push(S.specularColorMapUv),v.push(S.specularIntensityMapUv),v.push(S.transmissionMapUv),v.push(S.thicknessMapUv),v.push(S.combine),v.push(S.fogExp2),v.push(S.sizeAttenuation),v.push(S.morphTargetsCount),v.push(S.numSunLights),v.push(S.numDirLights),v.push(S.numPointLights),v.push(S.numSpotLights),v.push(S.numSpotLightMaps),v.push(S.numHemiLights),v.push(S.numRectAreaLights),v.push(S.numSunLightShadows),v.push(S.numDirLightShadows),v.push(S.numPointLightShadows),v.push(S.numSpotLightShadows),v.push(S.numSpotLightShadowsWithMaps),v.push(S.numLightProbes),v.push(S.numLightProbeGrids),v.push(S.shadowMapType),v.push(S.toneMapping),v.push(S.numClippingPlanes),v.push(S.numClipIntersection),v.push(S.depthPacking)}function p(v,S){o.disableAll(),S.instancing&&o.enable(0),S.instancingColor&&o.enable(1),S.instancingMorph&&o.enable(2),S.matcap&&o.enable(3),S.envMap&&o.enable(4),S.normalMapObjectSpace&&o.enable(5),S.normalMapTangentSpace&&o.enable(6),S.clearcoat&&o.enable(7),S.iridescence&&o.enable(8),S.alphaTest&&o.enable(9),S.vertexColors&&o.enable(10),S.vertexAlphas&&o.enable(11),S.vertexUv1s&&o.enable(12),S.vertexUv2s&&o.enable(13),S.vertexUv3s&&o.enable(14),S.vertexTangents&&o.enable(15),S.anisotropy&&o.enable(16),S.alphaHash&&o.enable(17),S.batching&&o.enable(18),S.dispersion&&o.enable(19),S.retroreflection&&o.enable(24),S.diffuseRoughness&&o.enable(25),S.batchingColor&&o.enable(20),S.gradientMap&&o.enable(21),S.packedNormalMap&&o.enable(22),S.vertexNormals&&o.enable(23),v.push(o.mask),o.disableAll(),S.fog&&o.enable(0),S.useFog&&o.enable(1),S.flatShading&&o.enable(2),S.logarithmicDepthBuffer&&o.enable(3),S.reversedDepthBuffer&&o.enable(4),S.skinning&&o.enable(5),S.morphTargets&&o.enable(6),S.morphNormals&&o.enable(7),S.morphColors&&o.enable(8),S.premultipliedAlpha&&o.enable(9),S.shadowMapEnabled&&o.enable(10),S.doubleSided&&o.enable(11),S.flipSided&&o.enable(12),S.useDepthPacking&&o.enable(13),S.dithering&&o.enable(14),S.transmission&&o.enable(15),S.sheen&&o.enable(16),S.opaque&&o.enable(17),S.pointsUvs&&o.enable(18),S.decodeVideoTexture&&o.enable(19),S.decodeVideoTextureEmissive&&o.enable(20),S.alphaToCoverage&&o.enable(21),S.numLightProbeGrids>0&&o.enable(22),S.hasPositionAttribute&&o.enable(23),v.push(o.mask)}function x(v){let S=u[v.type],I;if(S){let C=on[S];I=Rn.clone(C.uniforms)}else I=v.uniforms;return I}function E(v,S){let I=h.get(S);return I!==void 0?++I.usedTimes:(I=new Sb(t,S,v,s),c.push(I),h.set(S,I)),I}function _(v){if(--v.usedTimes===0){let S=c.indexOf(v);c[S]=c[c.length-1],c.pop(),h.delete(v.cacheKey),v.destroy()}}function T(v){a.remove(v)}function w(){a.dispose()}return{getParameters:g,getProgramCacheKey:y,getUniforms:x,acquireProgram:E,releaseProgram:_,releaseShaderCache:T,programs:c,dispose:w}}function Eb(){let t=new WeakMap;function e(o){return t.has(o)}function i(o){let a=t.get(o);return a===void 0&&(a={},t.set(o,a)),a}function n(o){t.delete(o)}function s(o,a,l){t.get(o)[a]=l}function r(){t=new WeakMap}return{has:e,get:i,remove:n,update:s,dispose:r}}function Ab(t,e){return t.groupOrder!==e.groupOrder?t.groupOrder-e.groupOrder:t.renderOrder!==e.renderOrder?t.renderOrder-e.renderOrder:t.material.id!==e.material.id?t.material.id-e.material.id:t.materialVariant!==e.materialVariant?t.materialVariant-e.materialVariant:t.z!==e.z?t.z-e.z:t.id-e.id}function lf(t,e){return t.groupOrder!==e.groupOrder?t.groupOrder-e.groupOrder:t.renderOrder!==e.renderOrder?t.renderOrder-e.renderOrder:t.z!==e.z?e.z-t.z:t.id-e.id}function cf(){let t=[],e=0,i=[],n=[],s=[];function r(){e=0,i.length=0,n.length=0,s.length=0}function o(u){let f=0;return u.isInstancedMesh&&(f+=2),u.isSkinnedMesh&&(f+=1),f}function a(u,f,g,y,m,p){let x=t[e];return x===void 0?(x={id:u.id,object:u,geometry:f,material:g,materialVariant:o(u),groupOrder:y,renderOrder:u.renderOrder,z:m,group:p},t[e]=x):(x.id=u.id,x.object=u,x.geometry=f,x.material=g,x.materialVariant=o(u),x.groupOrder=y,x.renderOrder=u.renderOrder,x.z=m,x.group=p),e++,x}function l(u,f,g,y,m,p,x){x.reversedDepth===!0&&(m=-m);let E=a(u,f,g,y,m,p);g.transmission>0?n.push(E):g.transparent===!0?s.push(E):i.push(E)}function c(u,f,g,y,m,p){let x=a(u,f,g,y,m,p);g.transmission>0?n.unshift(x):g.transparent===!0?s.unshift(x):i.unshift(x)}function h(u,f){i.length>1&&i.sort(u||Ab),n.length>1&&n.sort(f||lf),s.length>1&&s.sort(f||lf)}function d(){for(let u=e,f=t.length;u<f;u++){let g=t[u];if(g.id===null)break;g.id=null,g.object=null,g.geometry=null,g.material=null,g.group=null}}return{opaque:i,transmissive:n,transparent:s,init:r,push:l,unshift:c,finish:d,sort:h}}function Rb(){let t=new WeakMap;function e(n,s){let r=t.get(n),o;return r===void 0?(o=new cf,t.set(n,[o])):s>=r.length?(o=new cf,r.push(o)):o=r[s],o}function i(){t=new WeakMap}return{get:e,dispose:i}}function Cb(){let t={};return{get:function(e){if(t[e.id]!==void 0)return t[e.id];let i;switch(e.type){case"SunLight":case"DirectionalLight":i={direction:new P,color:new L};break;case"SpotLight":i={position:new P,direction:new P,color:new L,distance:0,coneCos:0,penumbraCos:0,decay:0};break;case"PointLight":i={position:new P,color:new L,distance:0,decay:0};break;case"HemisphereLight":i={direction:new P,skyColor:new L,groundColor:new L};break;case"RectAreaLight":i={color:new L,position:new P,halfWidth:new P,halfHeight:new P};break}return t[e.id]=i,i}}}function Pb(){let t={};return{get:function(e){if(t[e.id]!==void 0)return t[e.id];let i;switch(e.type){case"SunLight":case"DirectionalLight":i={shadowIntensity:1,shadowBias:0,shadowNormalBias:0,shadowRadius:1,shadowMapSize:new oe};break;case"SpotLight":i={shadowIntensity:1,shadowBias:0,shadowNormalBias:0,shadowRadius:1,shadowMapSize:new oe};break;case"PointLight":i={shadowIntensity:1,shadowBias:0,shadowNormalBias:0,shadowRadius:1,shadowMapSize:new oe,shadowCameraNear:1,shadowCameraFar:1e3};break}return t[e.id]=i,i}}}var Ib=0;function Db(t,e){return(e.castShadow?2:0)-(t.castShadow?2:0)+(e.map?1:0)-(t.map?1:0)}function Lb(t){let e=new Cb,i=Pb(),n={version:0,hash:{sunLength:-1,directionalLength:-1,pointLength:-1,spotLength:-1,rectAreaLength:-1,hemiLength:-1,numSunShadows:-1,numDirectionalShadows:-1,numPointShadows:-1,numSpotShadows:-1,numSpotMaps:-1,numLightProbes:-1},ambient:[0,0,0],probe:[],sun:[],sunShadow:[],sunShadowMap:[],sunShadowMatrix:[],sunShadowCascade:[],directional:[],directionalShadow:[],directionalShadowMap:[],directionalShadowMatrix:[],spot:[],spotLightMap:[],spotShadow:[],spotShadowMap:[],spotLightMatrix:[],rectArea:[],rectAreaLTC1:null,rectAreaLTC2:null,point:[],pointShadow:[],pointShadowMap:[],pointShadowMatrix:[],hemi:[],numSpotLightShadowsWithMaps:0,numLightProbes:0};for(let c=0;c<9;c++)n.probe.push(new P);let s=new P,r=new at,o=new at;function a(c){let h=0,d=0,u=0;for(let k=0;k<9;k++)n.probe[k].set(0,0,0);let f=0,g=0,y=0,m=0,p=0,x=0,E=0,_=0,T=0,w=0,v=0,S=0,I=0,C=0;c.sort(Db);for(let k=0,O=c.length;k<O;k++){let R=c[k],F=R.color,X=R.intensity,H=R.distance,te=null;if(R.shadow&&R.shadow.map&&(R.shadow.map.texture.format===es?te=R.shadow.map.texture:te=R.shadow.map.depthTexture||R.shadow.map.texture),R.isAmbientLight)h+=F.r*X,d+=F.g*X,u+=F.b*X;else if(R.isLightProbe){for(let q=0;q<9;q++)n.probe[q].addScaledVector(R.sh.coefficients[q],X);C++}else if(R.isSunLight){let q=e.get(R);if(q.color.copy(R.color).multiplyScalar(R.intensity),R.castShadow){let J=R.shadow,ie=i.get(R);ie.shadowIntensity=J.intensity,ie.shadowBias=J.bias,ie.shadowNormalBias=J.normalBias,ie.shadowRadius=J.radius,ie.shadowMapSize.copy(J.mapSize).multiply(J.getFrameExtents()),n.sunShadow[g]=ie,n.sunShadowMap[g]=te;let Me=J.getViewportCount();for(let Pe=0;Pe<Me;Pe++)n.sunShadowMatrix[y+Pe]=J.getMatrix(Pe),n.sunShadowCascade[y+Pe]=J._cascadeData[Pe];y+=Me,g++}n.sun[f]=q,f++}else if(R.isDirectionalLight){let q=e.get(R);if(q.color.copy(R.color).multiplyScalar(R.intensity),R.castShadow){let J=R.shadow,ie=i.get(R);ie.shadowIntensity=J.intensity,ie.shadowBias=J.bias,ie.shadowNormalBias=J.normalBias,ie.shadowRadius=J.radius,ie.shadowMapSize=J.mapSize,n.directionalShadow[m]=ie,n.directionalShadowMap[m]=te,n.directionalShadowMatrix[m]=R.shadow.matrix,T++}n.directional[m]=q,m++}else if(R.isSpotLight){let q=e.get(R);q.position.setFromMatrixPosition(R.matrixWorld),q.color.copy(F).multiplyScalar(X),q.distance=H,q.coneCos=Math.cos(R.angle),q.penumbraCos=Math.cos(R.angle*(1-R.penumbra)),q.decay=R.decay,n.spot[x]=q;let J=R.shadow;if(R.map&&(n.spotLightMap[S]=R.map,S++,J.updateMatrices(R),R.castShadow&&I++),n.spotLightMatrix[x]=J.matrix,R.castShadow){let ie=i.get(R);ie.shadowIntensity=J.intensity,ie.shadowBias=J.bias,ie.shadowNormalBias=J.normalBias,ie.shadowRadius=J.radius,ie.shadowMapSize=J.mapSize,n.spotShadow[x]=ie,n.spotShadowMap[x]=te,v++}x++}else if(R.isRectAreaLight){let q=e.get(R);q.color.copy(F).multiplyScalar(X),q.halfWidth.set(R.width*.5,0,0),q.halfHeight.set(0,R.height*.5,0),n.rectArea[E]=q,E++}else if(R.isPointLight){let q=e.get(R);if(q.color.copy(R.color).multiplyScalar(R.intensity),q.distance=R.distance,q.decay=R.decay,R.castShadow){let J=R.shadow,ie=i.get(R);ie.shadowIntensity=J.intensity,ie.shadowBias=J.bias,ie.shadowNormalBias=J.normalBias,ie.shadowRadius=J.radius,ie.shadowMapSize=J.mapSize,ie.shadowCameraNear=J.camera.near,ie.shadowCameraFar=J.camera.far,n.pointShadow[p]=ie,n.pointShadowMap[p]=te,n.pointShadowMatrix[p]=R.shadow.matrix,w++}n.point[p]=q,p++}else if(R.isHemisphereLight){let q=e.get(R);q.skyColor.copy(R.color).multiplyScalar(X),q.groundColor.copy(R.groundColor).multiplyScalar(X),n.hemi[_]=q,_++}}E>0&&(t.has("OES_texture_float_linear")===!0?(n.rectAreaLTC1=be.LTC_FLOAT_1,n.rectAreaLTC2=be.LTC_FLOAT_2):(n.rectAreaLTC1=be.LTC_HALF_1,n.rectAreaLTC2=be.LTC_HALF_2)),n.ambient[0]=h,n.ambient[1]=d,n.ambient[2]=u;let U=n.hash;(U.sunLength!==f||U.directionalLength!==m||U.pointLength!==p||U.spotLength!==x||U.rectAreaLength!==E||U.hemiLength!==_||U.numSunShadows!==g||U.numDirectionalShadows!==T||U.numPointShadows!==w||U.numSpotShadows!==v||U.numSpotMaps!==S||U.numLightProbes!==C)&&(n.sun.length=f,n.directional.length=m,n.spot.length=x,n.rectArea.length=E,n.point.length=p,n.hemi.length=_,n.sunShadow.length=g,n.sunShadowMap.length=g,n.sunShadowMatrix.length=y,n.sunShadowCascade.length=y,n.directionalShadow.length=T,n.directionalShadowMap.length=T,n.directionalShadowMatrix.length=T,n.pointShadow.length=w,n.pointShadowMap.length=w,n.pointShadowMatrix.length=w,n.spotShadow.length=v,n.spotShadowMap.length=v,n.spotLightMatrix.length=v+S-I,n.spotLightMap.length=S,n.numSpotLightShadowsWithMaps=I,n.numLightProbes=C,U.sunLength=f,U.directionalLength=m,U.pointLength=p,U.spotLength=x,U.rectAreaLength=E,U.hemiLength=_,U.numSunShadows=g,U.numDirectionalShadows=T,U.numPointShadows=w,U.numSpotShadows=v,U.numSpotMaps=S,U.numLightProbes=C,n.version=Ib++)}function l(c,h){let d=0,u=0,f=0,g=0,y=0,m=0,p=h.matrixWorldInverse;for(let x=0,E=c.length;x<E;x++){let _=c[x];if(_.isSunLight){let T=n.sun[d];T.direction.setFromMatrixPosition(_.matrixWorld),T.direction.transformDirection(p),d++}else if(_.isDirectionalLight){let T=n.directional[u];T.direction.setFromMatrixPosition(_.matrixWorld),s.setFromMatrixPosition(_.target.matrixWorld),T.direction.sub(s),T.direction.transformDirection(p),u++}else if(_.isSpotLight){let T=n.spot[g];T.position.setFromMatrixPosition(_.matrixWorld),T.position.applyMatrix4(p),T.direction.setFromMatrixPosition(_.matrixWorld),s.setFromMatrixPosition(_.target.matrixWorld),T.direction.sub(s),T.direction.transformDirection(p),g++}else if(_.isRectAreaLight){let T=n.rectArea[y];T.position.setFromMatrixPosition(_.matrixWorld),T.position.applyMatrix4(p),o.identity(),r.copy(_.matrixWorld),r.premultiply(p),o.extractRotation(r),T.halfWidth.set(_.width*.5,0,0),T.halfHeight.set(0,_.height*.5,0),T.halfWidth.applyMatrix4(o),T.halfHeight.applyMatrix4(o),y++}else if(_.isPointLight){let T=n.point[f];T.position.setFromMatrixPosition(_.matrixWorld),T.position.applyMatrix4(p),f++}else if(_.isHemisphereLight){let T=n.hemi[m];T.direction.setFromMatrixPosition(_.matrixWorld),T.direction.transformDirection(p),m++}}}return{setup:a,setupView:l,state:n}}function hf(t){let e=new Lb(t),i=[],n=[],s=[];function r(d){h.camera=d,i.length=0,n.length=0,s.length=0}function o(d){d.isLightProbeGrid?s.push(d):i.push(d)}function a(d){n.push(d)}function l(){e.setup(i),s.sort((d,u)=>d.priority-u.priority||d.id-u.id)}function c(d){e.setupView(i,d)}let h={lightsArray:i,shadowsArray:n,lightProbeGridArray:s,camera:null,lights:e,transmissionRenderTarget:{},textureUnits:0};return{init:r,state:h,setupLights:l,setupLightsView:c,pushLight:o,pushShadow:a}}function Ub(t){let e=new WeakMap;function i(s,r=0){let o=e.get(s),a;return o===void 0?(a=new hf(t),e.set(s,[a])):r>=o.length?(a=new hf(t),o.push(a)):a=o[r],a}function n(){e=new WeakMap}return{get:i,dispose:n}}var Nb=`void main() {
	gl_Position = vec4( position, 1.0 );
}`,kb=`uniform sampler2D shadow_pass;
uniform vec2 resolution;
uniform float radius;
void main() {
	const float samples = float( VSM_SAMPLES );
	float mean = 0.0;
	float squared_mean = 0.0;
	float uvStride = samples <= 1.0 ? 0.0 : 2.0 / ( samples - 1.0 );
	float uvStart = samples <= 1.0 ? 0.0 : - 1.0;
	for ( float i = 0.0; i < samples; i ++ ) {
		float uvOffset = uvStart + i * uvStride;
		#ifdef HORIZONTAL_PASS
			vec2 distribution = texture2D( shadow_pass, ( gl_FragCoord.xy + vec2( uvOffset, 0.0 ) * radius ) / resolution ).rg;
			mean += distribution.x;
			squared_mean += distribution.y * distribution.y + distribution.x * distribution.x;
		#else
			float depth = texture2D( shadow_pass, ( gl_FragCoord.xy + vec2( 0.0, uvOffset ) * radius ) / resolution ).r;
			mean += depth;
			squared_mean += depth * depth;
		#endif
	}
	mean = mean / samples;
	squared_mean = squared_mean / samples;
	float std_dev = sqrt( max( 0.0, squared_mean - mean * mean ) );
	gl_FragColor = vec4( mean, std_dev, 0.0, 1.0 );
}`,Fb=[new P(1,0,0),new P(-1,0,0),new P(0,1,0),new P(0,-1,0),new P(0,0,1),new P(0,0,-1)],zb=[new P(0,-1,0),new P(0,-1,0),new P(0,0,1),new P(0,0,-1),new P(0,-1,0),new P(0,-1,0)],uf=new at,yo=new P,eh=new P;function Ob(t,e,i){let n=new qn,s=new oe,r=new oe,o=new yt,a=new ba,l=new Sa,c={},h=i.maxTextureSize,d={[sn]:ei,[ei]:sn,[jt]:jt},u=new ve({defines:{VSM_SAMPLES:8},uniforms:{shadow_pass:{value:null},resolution:{value:new oe},radius:{value:4}},vertexShader:Nb,fragmentShader:kb}),f=u.clone();f.defines.HORIZONTAL_PASS=1;let g=new ft;g.setAttribute("position",new Ve(new Float32Array([-1,-1,.5,3,-1,.5,-1,3,.5]),3));let y=new qe(g,u),m=this;this.enabled=!1,this.autoUpdate=!0,this.needsUpdate=!1,this.type=io;let p=this.type;this.render=function(w,v,S){if(m.enabled===!1||m.autoUpdate===!1&&m.needsUpdate===!1||w.length===0)return;this.type===Ua&&(Ne("WebGLShadowMap: PCFSoftShadowMap has been removed. Using PCFShadowMap instead."),this.type=io);let I=t.getRenderTarget(),C=t.getActiveCubeFace(),U=t.getActiveMipmapLevel(),k=t.state;k.setBlending(Tn),k.buffers.depth.getReversed()===!0?k.buffers.color.setClear(0,0,0,0):k.buffers.color.setClear(1,1,1,1),k.buffers.depth.setTest(!0),k.setScissorTest(!1);let O=p!==this.type;O&&v.traverse(function(R){R.material&&(Array.isArray(R.material)?R.material.forEach(F=>F.needsUpdate=!0):R.material.needsUpdate=!0)});for(let R=0,F=w.length;R<F;R++){let X=w[R],H=X.shadow;if(H===void 0){Ne("WebGLShadowMap:",X,"has no shadow.");continue}if(H.autoUpdate===!1&&H.needsUpdate===!1)continue;s.copy(H.mapSize);let te=H.getFrameExtents();s.multiply(te),r.copy(H.mapSize),(s.x>h||s.y>h)&&(s.x>h&&(r.x=Math.floor(h/te.x),s.x=r.x*te.x,H.mapSize.x=r.x),s.y>h&&(r.y=Math.floor(h/te.y),s.y=r.y*te.y,H.mapSize.y=r.y));let q=t.state.buffers.depth.getReversed();if(H.camera._reversedDepth=q,H.map===null||O===!0){if(H.map!==null&&(H.map.depthTexture!==null&&(H.map.depthTexture.dispose(),H.map.depthTexture=null),H.map.dispose()),this.type===hr){if(X.isPointLight){Ne("WebGLShadowMap: VSM shadow maps are not supported for PointLights. Use PCF or BasicShadowMap instead.");continue}H.map=new Rt(s.x,s.y,{format:es,type:Ot,minFilter:Mt,magFilter:Mt,generateMipmaps:!1}),H.map.texture.name=X.name+".shadowMap",H.map.depthTexture=new wn(s.x,s.y,$i),H.map.depthTexture.name=X.name+".shadowMapDepth",H.map.depthTexture.format=xn,H.map.depthTexture.compareFunction=null,H.map.depthTexture.minFilter=Nt,H.map.depthTexture.magFilter=Nt}else X.isPointLight?(H.map=new _o(s.x),H.map.depthTexture=new Gr(s.x,Ki)):(H.map=new Rt(s.x,s.y),H.map.depthTexture=new wn(s.x,s.y,Ki)),H.map.depthTexture.name=X.name+".shadowMap",H.map.depthTexture.format=xn,this.type===io?(H.map.depthTexture.compareFunction=q?Vc:Hc,H.map.depthTexture.minFilter=Mt,H.map.depthTexture.magFilter=Mt):(H.map.depthTexture.compareFunction=null,H.map.depthTexture.minFilter=Nt,H.map.depthTexture.magFilter=Nt);H.camera.updateProjectionMatrix()}H.map.isWebGLCubeRenderTarget!==!0&&(H.map.width!==s.x||H.map.height!==s.y)&&H.map.setSize(s.x,s.y);let J=H.map.isWebGLCubeRenderTarget?6:H.getViewportCount();X.isPointLight!==!0&&H.updateMatrices(X,S);let ie=(H.camera.layers.mask&4294967294)!==0?H.camera.layers:S.layers;for(let Me=0;Me<J;Me++){let Pe=H.getCamera(Me);if(X.isPointLight){let Z=H.camera,ae=H.matrix,ye=X.distance||Z.far;ye!==Z.far&&(Z.far=ye,Z.updateProjectionMatrix()),yo.setFromMatrixPosition(X.matrixWorld),Z.position.copy(yo),eh.copy(Z.position),eh.add(Fb[Me]),Z.up.copy(zb[Me]),Z.lookAt(eh),Z.updateMatrixWorld(),ae.makeTranslation(-yo.x,-yo.y,-yo.z),uf.multiplyMatrices(Z.projectionMatrix,Z.matrixWorldInverse),H._frustum.setFromProjectionMatrix(uf,Z.coordinateSystem,Z.reversedDepth)}if(H.map.isWebGLCubeRenderTarget)t.setRenderTarget(H.map,Me),t.clear();else{Me===0&&(t.setRenderTarget(H.map),t.clear());let Z=H.getViewport(Me);o.set(r.x*Z.x,r.y*Z.y,r.x*Z.z,r.y*Z.w),k.viewport(o)}n=H.getFrustum(Me),_(v,S,Pe,X,ie,this.type)}H.isPointLightShadow!==!0&&this.type===hr&&x(H,S),H.needsUpdate=!1}p=this.type,m.needsUpdate=!1,t.setRenderTarget(I,C,U)};function x(w,v){let S=e.update(y);u.defines.VSM_SAMPLES!==w.blurSamples&&(u.defines.VSM_SAMPLES=w.blurSamples,f.defines.VSM_SAMPLES=w.blurSamples,u.needsUpdate=!0,f.needsUpdate=!0),w.mapPass===null?w.mapPass=new Rt(s.x,s.y,{format:es,type:Ot}):(w.mapPass.width!==w.map.width||w.mapPass.height!==w.map.height)&&w.mapPass.setSize(w.map.width,w.map.height),u.uniforms.shadow_pass.value=w.map.depthTexture,u.uniforms.resolution.value.set(w.map.width,w.map.height),u.uniforms.radius.value=w.radius,t.setRenderTarget(w.mapPass),t.clear(),t.renderBufferDirect(v,null,S,u,y,null),f.uniforms.shadow_pass.value=w.mapPass.texture,f.uniforms.resolution.value.set(w.map.width,w.map.height),f.uniforms.radius.value=w.radius,t.setRenderTarget(w.map),t.clear(),t.renderBufferDirect(v,null,S,f,y,null)}function E(w,v,S,I){let C=null,U=S.isPointLight===!0?w.customDistanceMaterial:w.customDepthMaterial;if(U!==void 0)C=U;else if(C=S.isPointLight===!0?l:a,t.localClippingEnabled&&v.clipShadows===!0&&Array.isArray(v.clippingPlanes)&&v.clippingPlanes.length!==0||v.displacementMap&&v.displacementScale!==0||v.alphaMap&&v.alphaTest>0||v.map&&v.alphaTest>0||v.alphaToCoverage===!0){let k=C.uuid,O=v.uuid,R=c[k];R===void 0&&(R={},c[k]=R);let F=R[O];F===void 0&&(F=C.clone(),R[O]=F,v.addEventListener("dispose",T)),C=F}if(C.visible=v.visible,C.wireframe=v.wireframe,I===hr?C.side=v.shadowSide!==null?v.shadowSide:v.side:C.side=v.shadowSide!==null?v.shadowSide:d[v.side],C.alphaMap=v.alphaMap,C.alphaTest=v.alphaToCoverage===!0?.5:v.alphaTest,C.map=v.map,C.clipShadows=v.clipShadows,C.clippingPlanes=v.clippingPlanes,C.clipIntersection=v.clipIntersection,C.displacementMap=v.displacementMap,C.displacementScale=v.displacementScale,C.displacementBias=v.displacementBias,C.wireframeLinewidth=v.wireframeLinewidth,C.linewidth=v.linewidth,S.isPointLight===!0&&C.isMeshDistanceMaterial===!0){let k=t.properties.get(C);k.light=S}return C}function _(w,v,S,I,C,U){if(w.visible===!1)return;if(w.layers.test(C)&&(w.isMesh||w.isLine||w.isPoints)&&(w.castShadow||w.receiveShadow&&U===hr)&&(!w.frustumCulled||w.intersectsFrustum(n))){w.modelViewMatrix.multiplyMatrices(S.matrixWorldInverse,w.matrixWorld);let R=e.update(w),F=w.material;if(Array.isArray(F)){let X=R.groups;for(let H=0,te=X.length;H<te;H++){let q=X[H],J=F[q.materialIndex];if(J&&J.visible){let ie=E(w,J,I,U);w.onBeforeShadow(t,w,v,S,R,ie,q),t.renderBufferDirect(S,null,R,ie,w,q),w.onAfterShadow(t,w,v,S,R,ie,q)}}}else if(F.visible){let X=E(w,F,I,U);w.onBeforeShadow(t,w,v,S,R,X,null),t.renderBufferDirect(S,null,R,X,w,null),w.onAfterShadow(t,w,v,S,R,X,null)}}let O=w.children;for(let R=0,F=O.length;R<F;R++)_(O[R],v,S,I,C,U)}function T(w){w.target.removeEventListener("dispose",T);for(let S in c){let I=c[S],C=w.target.uuid;C in I&&(I[C].dispose(),delete I[C])}}}function Bb(t,e){function i(){let D=!1,Q=new yt,j=null,fe=new yt(0,0,0,0);return{setMask:function(le){j!==le&&!D&&(t.colorMask(le,le,le,le),j=le)},setLocked:function(le){D=le},setClear:function(le,he,Ie,We,re){re===!0&&(le*=We,he*=We,Ie*=We),Q.set(le,he,Ie,We),fe.equals(Q)===!1&&(t.clearColor(le,he,Ie,We),fe.copy(Q))},reset:function(){D=!1,j=null,fe.set(-1,0,0,0)}}}function n(){let D=!1,Q=!1,j=null,fe=null,le=null;return{setReversed:function(he){if(Q!==he){let Ie=e.get("EXT_clip_control");he?Ie.clipControlEXT(Ie.LOWER_LEFT_EXT,Ie.ZERO_TO_ONE_EXT):Ie.clipControlEXT(Ie.LOWER_LEFT_EXT,Ie.NEGATIVE_ONE_TO_ONE_EXT),Q=he;let We=le;le=null,this.setClear(We)}},getReversed:function(){return Q},setTest:function(he){he?se(t.DEPTH_TEST):Te(t.DEPTH_TEST)},setMask:function(he){j!==he&&!D&&(t.depthMask(he),j=he)},setFunc:function(he){if(Q&&(he=zd[he]),fe!==he){switch(he){case oa:t.depthFunc(t.NEVER);break;case aa:t.depthFunc(t.ALWAYS);break;case la:t.depthFunc(t.LESS);break;case Ys:t.depthFunc(t.LEQUAL);break;case ca:t.depthFunc(t.EQUAL);break;case ha:t.depthFunc(t.GEQUAL);break;case ua:t.depthFunc(t.GREATER);break;case da:t.depthFunc(t.NOTEQUAL);break;default:t.depthFunc(t.LEQUAL)}fe=he}},setLocked:function(he){D=he},setClear:function(he){le!==he&&(le=he,Q&&(he=1-he),t.clearDepth(he))},reset:function(){D=!1,j=null,fe=null,le=null,Q=!1}}}function s(){let D=!1,Q=null,j=null,fe=null,le=null,he=null,Ie=null,We=null,re=null;return{setTest:function(Ue){D||(Ue?se(t.STENCIL_TEST):Te(t.STENCIL_TEST))},setMask:function(Ue){Q!==Ue&&!D&&(t.stencilMask(Ue),Q=Ue)},setFunc:function(Ue,Ge,_e){(j!==Ue||fe!==Ge||le!==_e)&&(t.stencilFunc(Ue,Ge,_e),j=Ue,fe=Ge,le=_e)},setOp:function(Ue,Ge,_e){(he!==Ue||Ie!==Ge||We!==_e)&&(t.stencilOp(Ue,Ge,_e),he=Ue,Ie=Ge,We=_e)},setLocked:function(Ue){D=Ue},setClear:function(Ue){re!==Ue&&(t.clearStencil(Ue),re=Ue)},reset:function(){D=!1,Q=null,j=null,fe=null,le=null,he=null,Ie=null,We=null,re=null}}}let r=new i,o=new n,a=new s,l={},c=new WeakMap,h={},d={},u={},f=new WeakMap,g=[],y=null,m=!1,p=null,x=null,E=null,_=null,T=null,w=null,v=null,S=new L(0,0,0),I=0,C=!1,U=null,k=null,O=null,R=null,F=null,X=t.getParameter(t.MAX_COMBINED_TEXTURE_IMAGE_UNITS),H=!1,te=0,q=t.getParameter(t.VERSION);q.indexOf("WebGL")!==-1?(te=parseFloat(/^WebGL (\d)/.exec(q)[1]),H=te>=1):q.indexOf("OpenGL ES")!==-1&&(te=parseFloat(/^OpenGL ES (\d)/.exec(q)[1]),H=te>=2);let J=null,ie={},Me=t.getParameter(t.SCISSOR_BOX),Pe=t.getParameter(t.VIEWPORT),Z=new yt().fromArray(Me),ae=new yt().fromArray(Pe);function ye(D,Q,j,fe){let le=new Uint8Array(4),he=t.createTexture();t.bindTexture(D,he),t.texParameteri(D,t.TEXTURE_MIN_FILTER,t.NEAREST),t.texParameteri(D,t.TEXTURE_MAG_FILTER,t.NEAREST);for(let Ie=0;Ie<j;Ie++)D===t.TEXTURE_3D||D===t.TEXTURE_2D_ARRAY?t.texImage3D(Q,0,t.RGBA,1,1,fe,0,t.RGBA,t.UNSIGNED_BYTE,le):t.texImage2D(Q+Ie,0,t.RGBA,1,1,0,t.RGBA,t.UNSIGNED_BYTE,le);return he}let xe={};xe[t.TEXTURE_2D]=ye(t.TEXTURE_2D,t.TEXTURE_2D,1),xe[t.TEXTURE_CUBE_MAP]=ye(t.TEXTURE_CUBE_MAP,t.TEXTURE_CUBE_MAP_POSITIVE_X,6),xe[t.TEXTURE_2D_ARRAY]=ye(t.TEXTURE_2D_ARRAY,t.TEXTURE_2D_ARRAY,1,1),xe[t.TEXTURE_3D]=ye(t.TEXTURE_3D,t.TEXTURE_3D,1,1),r.setClear(0,0,0,1),o.setClear(1),a.setClear(0),se(t.DEPTH_TEST),o.setFunc(Ys),ii(!1),_t(Ac),se(t.CULL_FACE),Dt(Tn);function se(D){h[D]!==!0&&(t.enable(D),h[D]=!0)}function Te(D){h[D]!==!1&&(t.disable(D),h[D]=!1)}function ze(D,Q){return u[D]!==Q?(t.bindFramebuffer(D,Q),u[D]=Q,D===t.DRAW_FRAMEBUFFER&&(u[t.FRAMEBUFFER]=Q),D===t.FRAMEBUFFER&&(u[t.DRAW_FRAMEBUFFER]=Q),!0):!1}function Le(D,Q){let j=g,fe=!1;if(D){j=f.get(Q),j===void 0&&(j=[],f.set(Q,j));let le=D.textures;if(j.length!==le.length||j[0]!==t.COLOR_ATTACHMENT0){for(let he=0,Ie=le.length;he<Ie;he++)j[he]=t.COLOR_ATTACHMENT0+he;j.length=le.length,fe=!0}}else j[0]!==t.BACK&&(j[0]=t.BACK,fe=!0);fe&&t.drawBuffers(j)}function nt(D){return y!==D?(t.useProgram(D),y=D,!0):!1}let ut={[ws]:t.FUNC_ADD,[ld]:t.FUNC_SUBTRACT,[cd]:t.FUNC_REVERSE_SUBTRACT};ut[hd]=t.MIN,ut[ud]=t.MAX;let Ye={[dd]:t.ZERO,[fd]:t.ONE,[pd]:t.SRC_COLOR,[Pc]:t.SRC_ALPHA,[_d]:t.SRC_ALPHA_SATURATE,[yd]:t.DST_COLOR,[gd]:t.DST_ALPHA,[md]:t.ONE_MINUS_SRC_COLOR,[Ic]:t.ONE_MINUS_SRC_ALPHA,[xd]:t.ONE_MINUS_DST_COLOR,[vd]:t.ONE_MINUS_DST_ALPHA,[bd]:t.CONSTANT_COLOR,[Sd]:t.ONE_MINUS_CONSTANT_COLOR,[Md]:t.CONSTANT_ALPHA,[wd]:t.ONE_MINUS_CONSTANT_ALPHA};function Dt(D,Q,j,fe,le,he,Ie,We,re,Ue){if(D===Tn){m===!0&&(Te(t.BLEND),m=!1);return}if(m===!1&&(se(t.BLEND),m=!0),D!==ad){if(D!==p||Ue!==C){if((x!==ws||T!==ws)&&(t.blendEquation(t.FUNC_ADD),x=ws,T=ws),Ue)switch(D){case ur:t.blendFuncSeparate(t.ONE,t.ONE_MINUS_SRC_ALPHA,t.ONE,t.ONE_MINUS_SRC_ALPHA);break;case zt:t.blendFunc(t.ONE,t.ONE);break;case Rc:t.blendFuncSeparate(t.ZERO,t.ONE_MINUS_SRC_COLOR,t.ZERO,t.ONE);break;case Cc:t.blendFuncSeparate(t.DST_COLOR,t.ONE_MINUS_SRC_ALPHA,t.ZERO,t.ONE);break;default:Fe("WebGLState: Invalid blending: ",D);break}else switch(D){case ur:t.blendFuncSeparate(t.SRC_ALPHA,t.ONE_MINUS_SRC_ALPHA,t.ONE,t.ONE_MINUS_SRC_ALPHA);break;case zt:t.blendFuncSeparate(t.SRC_ALPHA,t.ONE,t.ONE,t.ONE);break;case Rc:Fe("WebGLState: SubtractiveBlending requires material.premultipliedAlpha = true");break;case Cc:Fe("WebGLState: MultiplyBlending requires material.premultipliedAlpha = true");break;default:Fe("WebGLState: Invalid blending: ",D);break}E=null,_=null,w=null,v=null,S.set(0,0,0),I=0,p=D,C=Ue}return}le=le||Q,he=he||j,Ie=Ie||fe,(Q!==x||le!==T)&&(t.blendEquationSeparate(ut[Q],ut[le]),x=Q,T=le),(j!==E||fe!==_||he!==w||Ie!==v)&&(t.blendFuncSeparate(Ye[j],Ye[fe],Ye[he],Ye[Ie]),E=j,_=fe,w=he,v=Ie),(We.equals(S)===!1||re!==I)&&(t.blendColor(We.r,We.g,We.b,re),S.copy(We),I=re),p=D,C=!1}function Et(D,Q){D.side===jt?Te(t.CULL_FACE):se(t.CULL_FACE);let j=D.side===ei;Q&&(j=!j),ii(j),D.blending===ur&&D.transparent===!1?Dt(Tn):Dt(D.blending,D.blendEquation,D.blendSrc,D.blendDst,D.blendEquationAlpha,D.blendSrcAlpha,D.blendDstAlpha,D.blendColor,D.blendAlpha,D.premultipliedAlpha),o.setFunc(D.depthFunc),o.setTest(D.depthTest),o.setMask(D.depthWrite),r.setMask(D.colorWrite);let fe=D.stencilWrite;a.setTest(fe),fe&&(a.setMask(D.stencilWriteMask),a.setFunc(D.stencilFunc,D.stencilRef,D.stencilFuncMask),a.setOp(D.stencilFail,D.stencilZFail,D.stencilZPass)),At(D.polygonOffset,D.polygonOffsetFactor,D.polygonOffsetUnits),D.alphaToCoverage===!0?se(t.SAMPLE_ALPHA_TO_COVERAGE):Te(t.SAMPLE_ALPHA_TO_COVERAGE)}function ii(D){U!==D&&(D?t.frontFace(t.CW):t.frontFace(t.CCW),U=D)}function _t(D){D!==rd?(se(t.CULL_FACE),D!==k&&(D===Ac?t.cullFace(t.BACK):D===od?t.cullFace(t.FRONT):t.cullFace(t.FRONT_AND_BACK))):Te(t.CULL_FACE),k=D}function Bi(D){D!==O&&(H&&t.lineWidth(D),O=D)}function At(D,Q,j){D?(se(t.POLYGON_OFFSET_FILL),(R!==Q||F!==j)&&(R=Q,F=j,o.getReversed()&&(Q=-Q,j=-j),t.polygonOffset(Q,j))):Te(t.POLYGON_OFFSET_FILL)}function di(D){D?se(t.SCISSOR_TEST):Te(t.SCISSOR_TEST)}function Ft(D){D===void 0&&(D=t.TEXTURE0+X-1),J!==D&&(t.activeTexture(D),J=D)}function fi(D,Q,j){j===void 0&&(J===null?j=t.TEXTURE0+X-1:j=J);let fe=ie[j];fe===void 0&&(fe={type:void 0,texture:void 0},ie[j]=fe),(fe.type!==D||fe.texture!==Q)&&(J!==j&&(t.activeTexture(j),J=j),t.bindTexture(D,Q||xe[D]),fe.type=D,fe.texture=Q)}function z(){let D=ie[J];D!==void 0&&D.type!==void 0&&(t.bindTexture(D.type,null),D.type=void 0,D.texture=void 0)}function wi(){try{t.compressedTexImage2D(...arguments)}catch(D){Fe("WebGLState:",D)}}function st(){try{t.compressedTexImage3D(...arguments)}catch(D){Fe("WebGLState:",D)}}function lt(){try{t.texSubImage2D(...arguments)}catch(D){Fe("WebGLState:",D)}}function pe(){try{t.texSubImage3D(...arguments)}catch(D){Fe("WebGLState:",D)}}function bt(){try{t.compressedTexSubImage2D(...arguments)}catch(D){Fe("WebGLState:",D)}}function De(){try{t.compressedTexSubImage3D(...arguments)}catch(D){Fe("WebGLState:",D)}}function ke(){try{t.texStorage2D(...arguments)}catch(D){Fe("WebGLState:",D)}}function A(){try{t.texStorage3D(...arguments)}catch(D){Fe("WebGLState:",D)}}function b(){try{t.texImage2D(...arguments)}catch(D){Fe("WebGLState:",D)}}function B(){try{t.texImage3D(...arguments)}catch(D){Fe("WebGLState:",D)}}function ne(D){return d[D]!==void 0?d[D]:t.getParameter(D)}function ee(D,Q){d[D]!==Q&&(t.pixelStorei(D,Q),d[D]=Q)}function ce(D){Z.equals(D)===!1&&(t.scissor(D.x,D.y,D.z,D.w),Z.copy(D))}function ue(D){ae.equals(D)===!1&&(t.viewport(D.x,D.y,D.z,D.w),ae.copy(D))}function K(D,Q){let j=c.get(Q);j===void 0&&(j=new WeakMap,c.set(Q,j));let fe=j.get(D);fe===void 0&&(fe=t.getUniformBlockIndex(Q,D.name),t.uniformBlockBinding(Q,fe,fe),j.set(D,fe))}function $(D,Q,j){let le=c.get(Q).get(D);l[le]!==j&&(t.bindBufferBase(t.UNIFORM_BUFFER,le,j),l[le]=j)}function de(){t.disable(t.BLEND),t.disable(t.CULL_FACE),t.disable(t.DEPTH_TEST),t.disable(t.POLYGON_OFFSET_FILL),t.disable(t.SCISSOR_TEST),t.disable(t.STENCIL_TEST),t.disable(t.SAMPLE_ALPHA_TO_COVERAGE),t.blendEquation(t.FUNC_ADD),t.blendFunc(t.ONE,t.ZERO),t.blendFuncSeparate(t.ONE,t.ZERO,t.ONE,t.ZERO),t.blendColor(0,0,0,0),t.colorMask(!0,!0,!0,!0),t.clearColor(0,0,0,0),t.depthMask(!0),t.depthFunc(t.LESS),o.setReversed(!1),t.clearDepth(1),t.stencilMask(4294967295),t.stencilFunc(t.ALWAYS,0,4294967295),t.stencilOp(t.KEEP,t.KEEP,t.KEEP),t.clearStencil(0),t.cullFace(t.BACK),t.frontFace(t.CCW),t.polygonOffset(0,0),t.activeTexture(t.TEXTURE0),t.bindFramebuffer(t.FRAMEBUFFER,null),t.bindFramebuffer(t.DRAW_FRAMEBUFFER,null),t.bindFramebuffer(t.READ_FRAMEBUFFER,null),t.useProgram(null),t.lineWidth(1),t.scissor(0,0,t.canvas.width,t.canvas.height),t.viewport(0,0,t.canvas.width,t.canvas.height),t.pixelStorei(t.PACK_ALIGNMENT,4),t.pixelStorei(t.UNPACK_ALIGNMENT,4),t.pixelStorei(t.UNPACK_FLIP_Y_WEBGL,!1),t.pixelStorei(t.UNPACK_PREMULTIPLY_ALPHA_WEBGL,!1),t.pixelStorei(t.UNPACK_COLORSPACE_CONVERSION_WEBGL,t.BROWSER_DEFAULT_WEBGL),t.pixelStorei(t.PACK_ROW_LENGTH,0),t.pixelStorei(t.PACK_SKIP_PIXELS,0),t.pixelStorei(t.PACK_SKIP_ROWS,0),t.pixelStorei(t.UNPACK_ROW_LENGTH,0),t.pixelStorei(t.UNPACK_IMAGE_HEIGHT,0),t.pixelStorei(t.UNPACK_SKIP_PIXELS,0),t.pixelStorei(t.UNPACK_SKIP_ROWS,0),t.pixelStorei(t.UNPACK_SKIP_IMAGES,0),h={},d={},J=null,ie={},u={},l={},f=new WeakMap,g=[],y=null,m=!1,p=null,x=null,E=null,_=null,T=null,w=null,v=null,S=new L(0,0,0),I=0,C=!1,U=null,k=null,O=null,R=null,F=null,Z.set(0,0,t.canvas.width,t.canvas.height),ae.set(0,0,t.canvas.width,t.canvas.height),r.reset(),o.reset(),a.reset()}return{buffers:{color:r,depth:o,stencil:a},enable:se,disable:Te,bindFramebuffer:ze,drawBuffers:Le,useProgram:nt,setBlending:Dt,setMaterial:Et,setFlipSided:ii,setCullFace:_t,setLineWidth:Bi,setPolygonOffset:At,setScissorTest:di,activeTexture:Ft,bindTexture:fi,unbindTexture:z,compressedTexImage2D:wi,compressedTexImage3D:st,texImage2D:b,texImage3D:B,pixelStorei:ee,getParameter:ne,updateUBOMapping:K,uniformBlockBinding:$,texStorage2D:ke,texStorage3D:A,texSubImage2D:lt,texSubImage3D:pe,compressedTexSubImage2D:bt,compressedTexSubImage3D:De,scissor:ce,viewport:ue,reset:de}}function Hb(t,e,i,n,s,r,o){let a=e.has("WEBGL_multisampled_render_to_texture")?e.get("WEBGL_multisampled_render_to_texture"):null,l=typeof navigator>"u"?!1:/OculusBrowser/g.test(navigator.userAgent),c=new oe,h=new WeakMap,d=new Set,u,f=new WeakMap,g=new Set,y=new FinalizationRegistry(A=>g.delete(A)),m=!1;try{m=typeof OffscreenCanvas<"u"&&new OffscreenCanvas(1,1).getContext("2d")!==null}catch{}function p(A,b){return m?new OffscreenCanvas(A,b):Fr("canvas")}function x(A,b,B){let ne=1,ee=ke(A);if((ee.width>B||ee.height>B)&&(ne=B/Math.max(ee.width,ee.height)),ne<1)if(typeof HTMLImageElement<"u"&&A instanceof HTMLImageElement||typeof HTMLCanvasElement<"u"&&A instanceof HTMLCanvasElement||typeof ImageBitmap<"u"&&A instanceof ImageBitmap||typeof VideoFrame<"u"&&A instanceof VideoFrame){let ce=Math.floor(ne*ee.width),ue=Math.floor(ne*ee.height);u===void 0&&(u=p(ce,ue));let K=b?p(ce,ue):u;return K.width=ce,K.height=ue,K.getContext("2d").drawImage(A,0,0,ce,ue),Ne("WebGLRenderer: Texture has been resized from ("+ee.width+"x"+ee.height+") to ("+ce+"x"+ue+")."),K}else return"data"in A&&Ne("WebGLRenderer: Image in DataTexture is too big ("+ee.width+"x"+ee.height+")."),A;return A}function E(A){return A.generateMipmaps}function _(A){t.generateMipmap(A)}function T(A){return A.isWebGLCubeRenderTarget?t.TEXTURE_CUBE_MAP:A.isWebGL3DRenderTarget?t.TEXTURE_3D:A.isWebGLArrayRenderTarget||A.isCompressedArrayTexture?t.TEXTURE_2D_ARRAY:t.TEXTURE_2D}function w(A,b,B,ne,ee,ce=!1){if(A!==null){if(t[A]!==void 0)return t[A];Ne("WebGLRenderer: Attempt to use non-existing WebGL internal format '"+A+"'")}let ue;ne&&(ue=e.get("EXT_texture_norm16"),ue||Ne("WebGLRenderer: Unable to use normalized textures without EXT_texture_norm16 extension"));let K=b;if(b===t.RED&&(B===t.FLOAT&&(K=t.R32F),B===t.HALF_FLOAT&&(K=t.R16F),B===t.UNSIGNED_BYTE&&(K=t.R8),B===t.UNSIGNED_SHORT&&ue&&(K=ue.R16_EXT),B===t.SHORT&&ue&&(K=ue.R16_SNORM_EXT)),b===t.RED_INTEGER&&(B===t.UNSIGNED_BYTE&&(K=t.R8UI),B===t.UNSIGNED_SHORT&&(K=t.R16UI),B===t.UNSIGNED_INT&&(K=t.R32UI),B===t.BYTE&&(K=t.R8I),B===t.SHORT&&(K=t.R16I),B===t.INT&&(K=t.R32I)),b===t.RG&&(B===t.FLOAT&&(K=t.RG32F),B===t.HALF_FLOAT&&(K=t.RG16F),B===t.UNSIGNED_BYTE&&(K=t.RG8),B===t.UNSIGNED_SHORT&&ue&&(K=ue.RG16_EXT),B===t.SHORT&&ue&&(K=ue.RG16_SNORM_EXT)),b===t.RG_INTEGER&&(B===t.UNSIGNED_BYTE&&(K=t.RG8UI),B===t.UNSIGNED_SHORT&&(K=t.RG16UI),B===t.UNSIGNED_INT&&(K=t.RG32UI),B===t.BYTE&&(K=t.RG8I),B===t.SHORT&&(K=t.RG16I),B===t.INT&&(K=t.RG32I)),b===t.RGB_INTEGER&&(B===t.UNSIGNED_BYTE&&(K=t.RGB8UI),B===t.UNSIGNED_SHORT&&(K=t.RGB16UI),B===t.UNSIGNED_INT&&(K=t.RGB32UI),B===t.BYTE&&(K=t.RGB8I),B===t.SHORT&&(K=t.RGB16I),B===t.INT&&(K=t.RGB32I)),b===t.RGBA_INTEGER&&(B===t.UNSIGNED_BYTE&&(K=t.RGBA8UI),B===t.UNSIGNED_SHORT&&(K=t.RGBA16UI),B===t.UNSIGNED_INT&&(K=t.RGBA32UI),B===t.BYTE&&(K=t.RGBA8I),B===t.SHORT&&(K=t.RGBA16I),B===t.INT&&(K=t.RGBA32I)),b===t.RGB&&(B===t.UNSIGNED_SHORT&&ue&&(K=ue.RGB16_EXT),B===t.SHORT&&ue&&(K=ue.RGB16_SNORM_EXT),B===t.UNSIGNED_INT_5_9_9_9_REV&&(K=t.RGB9_E5),B===t.UNSIGNED_INT_10F_11F_11F_REV&&(K=t.R11F_G11F_B10F)),b===t.RGBA){let $=ce?kr:Ze.getTransfer(ee);B===t.FLOAT&&(K=t.RGBA32F),B===t.HALF_FLOAT&&(K=t.RGBA16F),B===t.UNSIGNED_BYTE&&(K=$===ot?t.SRGB8_ALPHA8:t.RGBA8),B===t.UNSIGNED_SHORT&&ue&&(K=ue.RGBA16_EXT),B===t.SHORT&&ue&&(K=ue.RGBA16_SNORM_EXT),B===t.UNSIGNED_SHORT_4_4_4_4&&(K=t.RGBA4),B===t.UNSIGNED_SHORT_5_5_5_1&&(K=t.RGB5_A1)}return(K===t.R16F||K===t.R32F||K===t.RG16F||K===t.RG32F||K===t.RGBA16F||K===t.RGBA32F)&&e.get("EXT_color_buffer_float"),K}function v(A,b){let B;return A?b===null||b===Ki||b===As?B=t.DEPTH24_STENCIL8:b===$i?B=t.DEPTH32F_STENCIL8:b===pr&&(B=t.DEPTH24_STENCIL8,Ne("DepthTexture: 16 bit depth attachment is not supported with stencil. Using 24-bit attachment.")):b===null||b===Ki||b===As?B=t.DEPTH_COMPONENT24:b===$i?B=t.DEPTH_COMPONENT32F:b===pr&&(B=t.DEPTH_COMPONENT16),B}function S(A,b){return E(A)===!0||A.isFramebufferTexture&&A.minFilter!==Nt&&A.minFilter!==Mt?Math.log2(Math.max(b.width,b.height))+1:A.mipmaps.length>0?A.mipmaps.length:A.isCompressedTexture&&Array.isArray(A.image)?b.mipmaps.length:1}function I(A){let b=new WeakRef(A);n.get(A).__ref=b,g.add(b),y.register(A,b,b)}function C(A){let b=n.get(A).__ref;b!==void 0&&(g.delete(b),y.unregister(b))}function U(A){O(A.target)}function k(A){R(A.target)}function O(A){A.removeEventListener("dispose",U),C(A),X(A),A.isVideoTexture&&h.delete(A),A.isHTMLTexture&&d.delete(A)}function R(A){A.removeEventListener("dispose",k),C(A),te(A)}function F(){for(let A of g){let b=A.deref();b!==void 0&&(b.isRenderTarget===!0?R(b):O(b))}g.clear(),d.clear()}function X(A){let b=n.get(A);if(b.__webglInit===void 0)return;let B=A.source,ne=f.get(B);if(ne){let ee=ne[b.__cacheKey];ee.usedTimes--,ee.usedTimes===0&&H(A),Object.keys(ne).length===0&&f.delete(B)}n.remove(A)}function H(A){let b=n.get(A);t.deleteTexture(b.__webglTexture);let B=A.source,ne=f.get(B);delete ne[b.__cacheKey],o.memory.textures--}function te(A){let b=n.get(A);b.__depthDisposeCallback&&b.__depthDisposeCallback();let B=A.depthTexture;if(B&&B.renderTarget===A&&O(B),A.isWebGLCubeRenderTarget)for(let ee=0;ee<6;ee++){if(Array.isArray(b.__webglFramebuffer[ee]))for(let ce=0;ce<b.__webglFramebuffer[ee].length;ce++)t.deleteFramebuffer(b.__webglFramebuffer[ee][ce]);else t.deleteFramebuffer(b.__webglFramebuffer[ee]);b.__webglDepthbuffer&&t.deleteRenderbuffer(b.__webglDepthbuffer[ee])}else{if(Array.isArray(b.__webglFramebuffer))for(let ee=0;ee<b.__webglFramebuffer.length;ee++)t.deleteFramebuffer(b.__webglFramebuffer[ee]);else t.deleteFramebuffer(b.__webglFramebuffer);if(b.__webglDepthbuffer&&t.deleteRenderbuffer(b.__webglDepthbuffer),b.__webglMultisampledFramebuffer&&t.deleteFramebuffer(b.__webglMultisampledFramebuffer),b.__webglColorRenderbuffer)for(let ee=0;ee<b.__webglColorRenderbuffer.length;ee++)b.__webglColorRenderbuffer[ee]&&t.deleteRenderbuffer(b.__webglColorRenderbuffer[ee]);b.__webglDepthRenderbuffer&&t.deleteRenderbuffer(b.__webglDepthRenderbuffer)}let ne=A.textures;for(let ee=0,ce=ne.length;ee<ce;ee++){let ue=n.get(ne[ee]);ue.__webglTexture&&(t.deleteTexture(ue.__webglTexture),o.memory.textures--),n.remove(ne[ee])}n.remove(A)}let q=0;function J(){q=0}function ie(){return q}function Me(A){q=A}function Pe(){let A=q;return A>=s.maxTextures&&Ne("WebGLTextures: Trying to use "+(A+1)+" texture units while this GPU supports only "+s.maxTextures),q+=1,A}function Z(A){let b=[];return b.push(A.wrapS),b.push(A.wrapT),b.push(A.wrapR||0),b.push(A.magFilter),b.push(A.minFilter),b.push(A.anisotropy),b.push(A.internalFormat),b.push(A.format),b.push(A.type),b.push(A.generateMipmaps),b.push(A.mipmapsAutoUpdate),b.push(A.premultiplyAlpha),b.push(A.flipY),b.push(A.unpackAlignment),b.push(A.colorSpace),b.join()}function ae(A,b){let B=n.get(A);if(A.isVideoTexture&&bt(A),A.isRenderTargetTexture===!1&&A.isExternalTexture!==!0&&A.version>0&&B.__version!==A.version){let ne=A.image;if(ne===null)Ne("WebGLRenderer: Texture marked for update but no image data found.");else if(ne.complete===!1)Ne("WebGLRenderer: Texture marked for update but image is incomplete");else{Et(B,A,b);return}}else A.isExternalTexture&&(B.__webglTexture=A.sourceTexture?A.sourceTexture:null);i.bindTexture(t.TEXTURE_2D,B.__webglTexture,t.TEXTURE0+b)}function ye(A,b){let B=n.get(A);if(A.isRenderTargetTexture===!1&&A.version>0&&B.__version!==A.version){Et(B,A,b);return}else A.isExternalTexture&&(B.__webglTexture=A.sourceTexture?A.sourceTexture:null);i.bindTexture(t.TEXTURE_2D_ARRAY,B.__webglTexture,t.TEXTURE0+b)}function xe(A,b){let B=n.get(A);if(A.isRenderTargetTexture===!1&&A.version>0&&B.__version!==A.version){Et(B,A,b);return}i.bindTexture(t.TEXTURE_3D,B.__webglTexture,t.TEXTURE0+b)}function se(A,b){let B=n.get(A);if(A.version>0&&B.__version!==A.version){ii(B,A,b);return}i.bindTexture(t.TEXTURE_CUBE_MAP,B.__webglTexture,t.TEXTURE0+b)}let Te={[Zs]:t.REPEAT,[Ti]:t.CLAMP_TO_EDGE,[js]:t.MIRRORED_REPEAT},ze={[Nt]:t.NEAREST,[Fa]:t.NEAREST_MIPMAP_NEAREST,[Es]:t.NEAREST_MIPMAP_LINEAR,[Mt]:t.LINEAR,[fr]:t.LINEAR_MIPMAP_NEAREST,[yi]:t.LINEAR_MIPMAP_LINEAR},Le={[Cd]:t.NEVER,[Gc]:t.ALWAYS,[Pd]:t.LESS,[Hc]:t.LEQUAL,[Id]:t.EQUAL,[Vc]:t.GEQUAL,[Dd]:t.GREATER,[Ld]:t.NOTEQUAL};function nt(A,b){if(b.type===$i&&e.has("OES_texture_float_linear")===!1&&(b.magFilter===Mt||b.magFilter===fr||b.magFilter===Es||b.magFilter===yi||b.minFilter===Mt||b.minFilter===fr||b.minFilter===Es||b.minFilter===yi)&&Ne("WebGLRenderer: Unable to use linear filtering with floating point textures. OES_texture_float_linear not supported on this device."),t.texParameteri(A,t.TEXTURE_WRAP_S,Te[b.wrapS]),t.texParameteri(A,t.TEXTURE_WRAP_T,Te[b.wrapT]),(A===t.TEXTURE_3D||A===t.TEXTURE_2D_ARRAY)&&t.texParameteri(A,t.TEXTURE_WRAP_R,Te[b.wrapR]),t.texParameteri(A,t.TEXTURE_MAG_FILTER,ze[b.magFilter]),t.texParameteri(A,t.TEXTURE_MIN_FILTER,ze[b.minFilter]),b.compareFunction&&(t.texParameteri(A,t.TEXTURE_COMPARE_MODE,t.COMPARE_REF_TO_TEXTURE),t.texParameteri(A,t.TEXTURE_COMPARE_FUNC,Le[b.compareFunction])),e.has("EXT_texture_filter_anisotropic")===!0){if(b.magFilter===Nt||b.minFilter!==Es&&b.minFilter!==yi||b.type===$i&&e.has("OES_texture_float_linear")===!1)return;if(b.anisotropy>1||n.get(b).__currentAnisotropy){let B=e.get("EXT_texture_filter_anisotropic");t.texParameterf(A,B.TEXTURE_MAX_ANISOTROPY_EXT,Math.min(b.anisotropy,s.getMaxAnisotropy())),n.get(b).__currentAnisotropy=b.anisotropy}}}function ut(A,b){let B=!1;A.__webglInit===void 0&&(A.__webglInit=!0,b.addEventListener("dispose",U),I(b));let ne=b.source,ee=f.get(ne);ee===void 0&&(ee={},f.set(ne,ee));let ce=Z(b);if(ce!==A.__cacheKey){ee[ce]===void 0&&(ee[ce]={texture:t.createTexture(),usedTimes:0},o.memory.textures++,B=!0),ee[ce].usedTimes++;let ue=ee[A.__cacheKey];ue!==void 0&&(ee[A.__cacheKey].usedTimes--,ue.usedTimes===0&&H(b)),A.__cacheKey=ce,A.__webglTexture=ee[ce].texture}return B}function Ye(A,b,B){return Math.floor(Math.floor(A/B)/b)}function Dt(A,b,B,ne){let ce=A.updateRanges;if(ce.length===0)i.texSubImage2D(t.TEXTURE_2D,0,0,0,b.width,b.height,B,ne,b.data);else{ce.sort((D,Q)=>D.start-Q.start);let ue=0;for(let D=1;D<ce.length;D++){let Q=ce[ue],j=ce[D],fe=Q.start+Q.count,le=Ye(j.start,b.width,4),he=Ye(Q.start,b.width,4);j.start<=fe+1&&le===he&&Ye(j.start+j.count-1,b.width,4)===le?Q.count=Math.max(Q.count,j.start+j.count-Q.start):(++ue,ce[ue]=j)}ce.length=ue+1;let K=i.getParameter(t.UNPACK_ROW_LENGTH),$=i.getParameter(t.UNPACK_SKIP_PIXELS),de=i.getParameter(t.UNPACK_SKIP_ROWS);i.pixelStorei(t.UNPACK_ROW_LENGTH,b.width);for(let D=0,Q=ce.length;D<Q;D++){let j=ce[D],fe=Math.floor(j.start/4),le=Math.ceil(j.count/4),he=fe%b.width,Ie=Math.floor(fe/b.width),We=le,re=1;i.pixelStorei(t.UNPACK_SKIP_PIXELS,he),i.pixelStorei(t.UNPACK_SKIP_ROWS,Ie),i.texSubImage2D(t.TEXTURE_2D,0,he,Ie,We,re,B,ne,b.data)}A.clearUpdateRanges(),i.pixelStorei(t.UNPACK_ROW_LENGTH,K),i.pixelStorei(t.UNPACK_SKIP_PIXELS,$),i.pixelStorei(t.UNPACK_SKIP_ROWS,de)}}function Et(A,b,B){let ne=t.TEXTURE_2D;(b.isDataArrayTexture||b.isCompressedArrayTexture)&&(ne=t.TEXTURE_2D_ARRAY),b.isData3DTexture&&(ne=t.TEXTURE_3D);let ee=ut(A,b),ce=b.source;i.bindTexture(ne,A.__webglTexture,t.TEXTURE0+B);let ue=n.get(ce);if(ce.version!==ue.__version||ee===!0){if(i.activeTexture(t.TEXTURE0+B),(typeof ImageBitmap<"u"&&b.image instanceof ImageBitmap)===!1){let re=Ze.getPrimaries(Ze.workingColorSpace),Ue=b.colorSpace===xi?null:Ze.getPrimaries(b.colorSpace),Ge=b.colorSpace===xi||re===Ue?t.NONE:t.BROWSER_DEFAULT_WEBGL;i.pixelStorei(t.UNPACK_FLIP_Y_WEBGL,b.flipY),i.pixelStorei(t.UNPACK_PREMULTIPLY_ALPHA_WEBGL,b.premultiplyAlpha),i.pixelStorei(t.UNPACK_COLORSPACE_CONVERSION_WEBGL,Ge)}i.pixelStorei(t.UNPACK_ALIGNMENT,b.unpackAlignment);let $=x(b.image,!1,s.maxTextureSize);$=De(b,$);let de=r.convert(b.format,b.colorSpace),D=r.convert(b.type),Q=w(b.internalFormat,de,D,b.normalized,b.colorSpace,b.isVideoTexture);nt(ne,b);let j,fe=b.mipmaps,le=b.isVideoTexture!==!0,he=ue.__version===void 0||ee===!0,Ie=ce.dataReady,We=S(b,$);if(b.isDepthTexture)Q=v(b.format===An,b.type),he&&(le?i.texStorage2D(t.TEXTURE_2D,1,Q,$.width,$.height):i.texImage2D(t.TEXTURE_2D,0,Q,$.width,$.height,0,de,D,null));else if(b.isDataTexture)if(fe.length>0){le&&he&&i.texStorage2D(t.TEXTURE_2D,We,Q,fe[0].width,fe[0].height);for(let re=0,Ue=fe.length;re<Ue;re++)j=fe[re],le?Ie&&i.texSubImage2D(t.TEXTURE_2D,re,0,0,j.width,j.height,de,D,j.data):i.texImage2D(t.TEXTURE_2D,re,Q,j.width,j.height,0,de,D,j.data);b.generateMipmaps=!1}else le?(he&&i.texStorage2D(t.TEXTURE_2D,We,Q,$.width,$.height),Ie&&Dt(b,$,de,D)):i.texImage2D(t.TEXTURE_2D,0,Q,$.width,$.height,0,de,D,$.data);else if(b.isCompressedTexture)if(b.isCompressedArrayTexture){le&&he&&i.texStorage3D(t.TEXTURE_2D_ARRAY,We,Q,fe[0].width,fe[0].height,$.depth);for(let re=0,Ue=fe.length;re<Ue;re++)if(j=fe[re],b.format!==ki)if(de!==null)if(le){if(Ie)if(b.layerUpdates.size>0){let Ge=Jc(j.width,j.height,b.format,b.type);for(let _e of b.layerUpdates){let pt=j.data.subarray(_e*Ge/j.data.BYTES_PER_ELEMENT,(_e+1)*Ge/j.data.BYTES_PER_ELEMENT);i.compressedTexSubImage3D(t.TEXTURE_2D_ARRAY,re,0,0,_e,j.width,j.height,1,de,pt)}}else i.compressedTexSubImage3D(t.TEXTURE_2D_ARRAY,re,0,0,0,j.width,j.height,$.depth,de,j.data)}else i.compressedTexImage3D(t.TEXTURE_2D_ARRAY,re,Q,j.width,j.height,$.depth,0,j.data,0,0);else Ne("WebGLRenderer: Attempt to load unsupported compressed texture format in .uploadTexture()");else le?Ie&&i.texSubImage3D(t.TEXTURE_2D_ARRAY,re,0,0,0,j.width,j.height,$.depth,de,D,j.data):i.texImage3D(t.TEXTURE_2D_ARRAY,re,Q,j.width,j.height,$.depth,0,de,D,j.data);b.layerUpdates.size>0&&b.clearLayerUpdates()}else{le&&he&&i.texStorage2D(t.TEXTURE_2D,We,Q,fe[0].width,fe[0].height);for(let re=0,Ue=fe.length;re<Ue;re++)j=fe[re],b.format!==ki?de!==null?le?Ie&&i.compressedTexSubImage2D(t.TEXTURE_2D,re,0,0,j.width,j.height,de,j.data):i.compressedTexImage2D(t.TEXTURE_2D,re,Q,j.width,j.height,0,j.data):Ne("WebGLRenderer: Attempt to load unsupported compressed texture format in .uploadTexture()"):le?Ie&&i.texSubImage2D(t.TEXTURE_2D,re,0,0,j.width,j.height,de,D,j.data):i.texImage2D(t.TEXTURE_2D,re,Q,j.width,j.height,0,de,D,j.data)}else if(b.isDataArrayTexture)if(le){if(he&&i.texStorage3D(t.TEXTURE_2D_ARRAY,We,Q,$.width,$.height,$.depth),Ie)if(b.layerUpdates.size>0){let re=Jc($.width,$.height,b.format,b.type);for(let Ue of b.layerUpdates){let Ge=$.data.subarray(Ue*re/$.data.BYTES_PER_ELEMENT,(Ue+1)*re/$.data.BYTES_PER_ELEMENT);i.texSubImage3D(t.TEXTURE_2D_ARRAY,0,0,0,Ue,$.width,$.height,1,de,D,Ge)}b.clearLayerUpdates()}else i.texSubImage3D(t.TEXTURE_2D_ARRAY,0,0,0,0,$.width,$.height,$.depth,de,D,$.data)}else i.texImage3D(t.TEXTURE_2D_ARRAY,0,Q,$.width,$.height,$.depth,0,de,D,$.data);else if(b.isData3DTexture)le?(he&&i.texStorage3D(t.TEXTURE_3D,We,Q,$.width,$.height,$.depth),Ie&&i.texSubImage3D(t.TEXTURE_3D,0,0,0,0,$.width,$.height,$.depth,de,D,$.data)):i.texImage3D(t.TEXTURE_3D,0,Q,$.width,$.height,$.depth,0,de,D,$.data);else if(b.isFramebufferTexture){if(he)if(le)i.texStorage2D(t.TEXTURE_2D,We,Q,$.width,$.height);else{let re=$.width,Ue=$.height;for(let Ge=0;Ge<We;Ge++)i.texImage2D(t.TEXTURE_2D,Ge,Q,re,Ue,0,de,D,null),re>>=1,Ue>>=1}}else if(b.isHTMLTexture){if("texElementImage2D"in t){let re=t.canvas;if(re.hasAttribute("layoutsubtree")||re.setAttribute("layoutsubtree","true"),$.parentNode!==re){re.appendChild($),d.add(b),re.onpaint=Ue=>{let Ge=Ue.changedElements;for(let _e of d)Ge.includes(_e.image)&&(_e.needsUpdate=!0)},re.requestPaint();return}if(t.texElementImage2D.length===3)t.texElementImage2D(t.TEXTURE_2D,t.RGBA8,$);else{let Ge=t.RGBA,_e=t.RGBA,pt=t.UNSIGNED_BYTE;t.texElementImage2D(t.TEXTURE_2D,0,Ge,_e,pt,$)}t.texParameteri(t.TEXTURE_2D,t.TEXTURE_MIN_FILTER,t.LINEAR),t.texParameteri(t.TEXTURE_2D,t.TEXTURE_WRAP_S,t.CLAMP_TO_EDGE),t.texParameteri(t.TEXTURE_2D,t.TEXTURE_WRAP_T,t.CLAMP_TO_EDGE)}}else if(fe.length>0){if(le&&he){let re=ke(fe[0]);i.texStorage2D(t.TEXTURE_2D,We,Q,re.width,re.height)}for(let re=0,Ue=fe.length;re<Ue;re++)j=fe[re],le?Ie&&i.texSubImage2D(t.TEXTURE_2D,re,0,0,de,D,j):i.texImage2D(t.TEXTURE_2D,re,Q,de,D,j);b.generateMipmaps=!1}else if(le){if(he){let re=ke($);i.texStorage2D(t.TEXTURE_2D,We,Q,re.width,re.height)}Ie&&i.texSubImage2D(t.TEXTURE_2D,0,0,0,de,D,$)}else i.texImage2D(t.TEXTURE_2D,0,Q,de,D,$);E(b)&&b.mipmapsAutoUpdate===!0&&_(ne),ue.__version=ce.version,b.onUpdate&&b.onUpdate(b)}A.__version=b.version}function ii(A,b,B){if(b.image.length!==6)return;let ne=ut(A,b),ee=b.source;i.bindTexture(t.TEXTURE_CUBE_MAP,A.__webglTexture,t.TEXTURE0+B);let ce=n.get(ee);if(ee.version!==ce.__version||ne===!0){i.activeTexture(t.TEXTURE0+B);let ue=Ze.getPrimaries(Ze.workingColorSpace),K=b.colorSpace===xi?null:Ze.getPrimaries(b.colorSpace),$=b.colorSpace===xi||ue===K?t.NONE:t.BROWSER_DEFAULT_WEBGL;i.pixelStorei(t.UNPACK_FLIP_Y_WEBGL,b.flipY),i.pixelStorei(t.UNPACK_PREMULTIPLY_ALPHA_WEBGL,b.premultiplyAlpha),i.pixelStorei(t.UNPACK_ALIGNMENT,b.unpackAlignment),i.pixelStorei(t.UNPACK_COLORSPACE_CONVERSION_WEBGL,$);let de=b.isCompressedTexture||b.image[0].isCompressedTexture,D=b.image[0]&&b.image[0].isDataTexture,Q=[];for(let _e=0;_e<6;_e++)!de&&!D?Q[_e]=x(b.image[_e],!0,s.maxCubemapSize):Q[_e]=D?b.image[_e].image:b.image[_e],Q[_e]=De(b,Q[_e]);let j=Q[0],fe=r.convert(b.format,b.colorSpace),le=r.convert(b.type),he=w(b.internalFormat,fe,le,b.normalized,b.colorSpace),Ie=b.isVideoTexture!==!0,We=ce.__version===void 0||ne===!0,re=ee.dataReady,Ue=S(b,j);nt(t.TEXTURE_CUBE_MAP,b);let Ge;if(b.isDepthTexture){if(he=v(b.format===An,b.type),We)if(Ie)i.texStorage2D(t.TEXTURE_CUBE_MAP,1,he,j.width,j.height);else for(let _e=0;_e<6;_e++)i.texImage2D(t.TEXTURE_CUBE_MAP_POSITIVE_X+_e,0,he,j.width,j.height,0,fe,le,null)}else if(de){Ie&&We&&i.texStorage2D(t.TEXTURE_CUBE_MAP,Ue,he,j.width,j.height);for(let _e=0;_e<6;_e++){Ge=Q[_e].mipmaps;for(let pt=0;pt<Ge.length;pt++){let Wt=Ge[pt];b.format!==ki?fe!==null?Ie?re&&i.compressedTexSubImage2D(t.TEXTURE_CUBE_MAP_POSITIVE_X+_e,pt,0,0,Wt.width,Wt.height,fe,Wt.data):i.compressedTexImage2D(t.TEXTURE_CUBE_MAP_POSITIVE_X+_e,pt,he,Wt.width,Wt.height,0,Wt.data):Ne("WebGLRenderer: Attempt to load unsupported compressed texture format in .setTextureCube()"):Ie?re&&i.texSubImage2D(t.TEXTURE_CUBE_MAP_POSITIVE_X+_e,pt,0,0,Wt.width,Wt.height,fe,le,Wt.data):i.texImage2D(t.TEXTURE_CUBE_MAP_POSITIVE_X+_e,pt,he,Wt.width,Wt.height,0,fe,le,Wt.data)}}}else{if(Ge=b.mipmaps,Ie&&We){Ge.length>0&&Ue++;let _e=ke(Q[0]);i.texStorage2D(t.TEXTURE_CUBE_MAP,Ue,he,_e.width,_e.height)}for(let _e=0;_e<6;_e++)if(D){Ie?re&&i.texSubImage2D(t.TEXTURE_CUBE_MAP_POSITIVE_X+_e,0,0,0,Q[_e].width,Q[_e].height,fe,le,Q[_e].data):i.texImage2D(t.TEXTURE_CUBE_MAP_POSITIVE_X+_e,0,he,Q[_e].width,Q[_e].height,0,fe,le,Q[_e].data);for(let pt=0;pt<Ge.length;pt++){let Ln=Ge[pt].image[_e].image;Ie?re&&i.texSubImage2D(t.TEXTURE_CUBE_MAP_POSITIVE_X+_e,pt+1,0,0,Ln.width,Ln.height,fe,le,Ln.data):i.texImage2D(t.TEXTURE_CUBE_MAP_POSITIVE_X+_e,pt+1,he,Ln.width,Ln.height,0,fe,le,Ln.data)}}else{Ie?re&&i.texSubImage2D(t.TEXTURE_CUBE_MAP_POSITIVE_X+_e,0,0,0,fe,le,Q[_e]):i.texImage2D(t.TEXTURE_CUBE_MAP_POSITIVE_X+_e,0,he,fe,le,Q[_e]);for(let pt=0;pt<Ge.length;pt++){let Wt=Ge[pt];Ie?re&&i.texSubImage2D(t.TEXTURE_CUBE_MAP_POSITIVE_X+_e,pt+1,0,0,fe,le,Wt.image[_e]):i.texImage2D(t.TEXTURE_CUBE_MAP_POSITIVE_X+_e,pt+1,he,fe,le,Wt.image[_e])}}}E(b)&&b.mipmapsAutoUpdate===!0&&_(t.TEXTURE_CUBE_MAP),ce.__version=ee.version,b.onUpdate&&b.onUpdate(b)}A.__version=b.version}function _t(A,b,B,ne,ee,ce){let ue=r.convert(B.format,B.colorSpace),K=r.convert(B.type),$=w(B.internalFormat,ue,K,B.normalized,B.colorSpace),de=n.get(b),D=n.get(B);if(D.__renderTarget=b,!de.__hasExternalTextures){let Q=Math.max(1,b.width>>ce),j=Math.max(1,b.height>>ce);ee===t.TEXTURE_3D||ee===t.TEXTURE_2D_ARRAY?i.texImage3D(ee,ce,$,Q,j,b.depth,0,ue,K,null):i.texImage2D(ee,ce,$,Q,j,0,ue,K,null)}i.bindFramebuffer(t.FRAMEBUFFER,A),pe(b)?a.framebufferTexture2DMultisampleEXT(t.FRAMEBUFFER,ne,ee,D.__webglTexture,0,lt(b)):(ee===t.TEXTURE_2D||ee>=t.TEXTURE_CUBE_MAP_POSITIVE_X&&ee<=t.TEXTURE_CUBE_MAP_NEGATIVE_Z)&&t.framebufferTexture2D(t.FRAMEBUFFER,ne,ee,D.__webglTexture,ce),i.bindFramebuffer(t.FRAMEBUFFER,null)}function Bi(A,b,B){if(t.bindRenderbuffer(t.RENDERBUFFER,A),b.depthBuffer){let ne=b.depthTexture,ee=ne&&ne.isDepthTexture?ne.type:null,ce=v(b.stencilBuffer,ee),ue=b.stencilBuffer?t.DEPTH_STENCIL_ATTACHMENT:t.DEPTH_ATTACHMENT;pe(b)?a.renderbufferStorageMultisampleEXT(t.RENDERBUFFER,lt(b),ce,b.width,b.height):B?t.renderbufferStorageMultisample(t.RENDERBUFFER,lt(b),ce,b.width,b.height):t.renderbufferStorage(t.RENDERBUFFER,ce,b.width,b.height),t.framebufferRenderbuffer(t.FRAMEBUFFER,ue,t.RENDERBUFFER,A)}else{let ne=b.textures;for(let ee=0;ee<ne.length;ee++){let ce=ne[ee],ue=r.convert(ce.format,ce.colorSpace),K=r.convert(ce.type),$=w(ce.internalFormat,ue,K,ce.normalized,ce.colorSpace);pe(b)?a.renderbufferStorageMultisampleEXT(t.RENDERBUFFER,lt(b),$,b.width,b.height):B?t.renderbufferStorageMultisample(t.RENDERBUFFER,lt(b),$,b.width,b.height):t.renderbufferStorage(t.RENDERBUFFER,$,b.width,b.height)}}t.bindRenderbuffer(t.RENDERBUFFER,null)}function At(A,b,B){let ne=b.isWebGLCubeRenderTarget===!0;if(i.bindFramebuffer(t.FRAMEBUFFER,A),!(b.depthTexture&&b.depthTexture.isDepthTexture))throw new Error("THREE.WebGLTextures: renderTarget.depthTexture must be an instance of THREE.DepthTexture.");let ee=n.get(b.depthTexture);ee.__renderTarget=b;let ce=ne?b.depthTexture.image[0]:b.depthTexture.image;(!ee.__webglTexture||ce.width!==b.width||ce.height!==b.height)&&(ce.width=b.width,ce.height=b.height,b.depthTexture.needsUpdate=!0),ne?se(b.depthTexture,0):ae(b.depthTexture,0);let ue=ee.__webglTexture,K=lt(b),$=ne?t.TEXTURE_CUBE_MAP_POSITIVE_X+B:t.TEXTURE_2D,de=b.depthTexture.format===An?t.DEPTH_STENCIL_ATTACHMENT:t.DEPTH_ATTACHMENT;if(b.depthTexture.format===xn)pe(b)?a.framebufferTexture2DMultisampleEXT(t.FRAMEBUFFER,de,$,ue,0,K):t.framebufferTexture2D(t.FRAMEBUFFER,de,$,ue,0);else if(b.depthTexture.format===An)pe(b)?a.framebufferTexture2DMultisampleEXT(t.FRAMEBUFFER,de,$,ue,0,K):t.framebufferTexture2D(t.FRAMEBUFFER,de,$,ue,0);else throw new Error("THREE.WebGLTextures: Unknown depthTexture format.")}function di(A){let b=n.get(A),B=A.isWebGLCubeRenderTarget===!0;if(b.__boundDepthTexture!==A.depthTexture){let ne=A.depthTexture;if(b.__depthDisposeCallback&&b.__depthDisposeCallback(),ne){let ee=()=>{delete b.__boundDepthTexture,delete b.__depthDisposeCallback,ne.removeEventListener("dispose",ee)};ne.addEventListener("dispose",ee),b.__depthDisposeCallback=ee}b.__boundDepthTexture=ne}if(A.depthTexture&&!b.__autoAllocateDepthBuffer)if(B)for(let ne=0;ne<6;ne++)At(b.__webglFramebuffer[ne],A,ne);else A.texture.mipmaps.length>0?At(b.__webglFramebuffer[0],A,0):At(b.__webglFramebuffer,A,0);else if(B){b.__webglDepthbuffer=[];for(let ne=0;ne<6;ne++)if(i.bindFramebuffer(t.FRAMEBUFFER,b.__webglFramebuffer[ne]),b.__webglDepthbuffer[ne]===void 0)b.__webglDepthbuffer[ne]=t.createRenderbuffer(),Bi(b.__webglDepthbuffer[ne],A,!1);else{let ee=A.stencilBuffer?t.DEPTH_STENCIL_ATTACHMENT:t.DEPTH_ATTACHMENT,ce=b.__webglDepthbuffer[ne];t.bindRenderbuffer(t.RENDERBUFFER,ce),t.framebufferRenderbuffer(t.FRAMEBUFFER,ee,t.RENDERBUFFER,ce)}}else if(A.texture.mipmaps.length>0?i.bindFramebuffer(t.FRAMEBUFFER,b.__webglFramebuffer[0]):i.bindFramebuffer(t.FRAMEBUFFER,b.__webglFramebuffer),b.__webglDepthbuffer===void 0)b.__webglDepthbuffer=t.createRenderbuffer(),Bi(b.__webglDepthbuffer,A,!1);else{let ee=A.stencilBuffer?t.DEPTH_STENCIL_ATTACHMENT:t.DEPTH_ATTACHMENT,ce=b.__webglDepthbuffer;t.bindRenderbuffer(t.RENDERBUFFER,ce),t.framebufferRenderbuffer(t.FRAMEBUFFER,ee,t.RENDERBUFFER,ce)}i.bindFramebuffer(t.FRAMEBUFFER,null)}function Ft(A,b,B){let ne=n.get(A);b!==void 0&&_t(ne.__webglFramebuffer,A,A.texture,t.COLOR_ATTACHMENT0,t.TEXTURE_2D,0),B!==void 0&&di(A)}function fi(A){let b=A.texture,B=n.get(A),ne=n.get(b);A.addEventListener("dispose",k),I(A);let ee=A.textures,ce=A.isWebGLCubeRenderTarget===!0,ue=ee.length>1;if(ue||(ne.__webglTexture===void 0&&(ne.__webglTexture=t.createTexture()),ne.__version=b.version,o.memory.textures++),ce){B.__webglFramebuffer=[];for(let K=0;K<6;K++)if(b.mipmaps.length>0){B.__webglFramebuffer[K]=[];for(let $=0;$<b.mipmaps.length;$++)B.__webglFramebuffer[K][$]=t.createFramebuffer()}else B.__webglFramebuffer[K]=t.createFramebuffer()}else{if(b.mipmaps.length>0){B.__webglFramebuffer=[];for(let K=0;K<b.mipmaps.length;K++)B.__webglFramebuffer[K]=t.createFramebuffer()}else B.__webglFramebuffer=t.createFramebuffer();if(ue)for(let K=0,$=ee.length;K<$;K++){let de=n.get(ee[K]);de.__webglTexture===void 0&&(de.__webglTexture=t.createTexture(),o.memory.textures++)}if(A.samples>0&&pe(A)===!1){B.__webglMultisampledFramebuffer=t.createFramebuffer(),B.__webglColorRenderbuffer=[],i.bindFramebuffer(t.FRAMEBUFFER,B.__webglMultisampledFramebuffer);for(let K=0;K<ee.length;K++){let $=ee[K];B.__webglColorRenderbuffer[K]=t.createRenderbuffer(),t.bindRenderbuffer(t.RENDERBUFFER,B.__webglColorRenderbuffer[K]);let de=r.convert($.format,$.colorSpace),D=r.convert($.type),Q=w($.internalFormat,de,D,$.normalized,$.colorSpace,A.isXRRenderTarget===!0),j=lt(A);t.renderbufferStorageMultisample(t.RENDERBUFFER,j,Q,A.width,A.height),t.framebufferRenderbuffer(t.FRAMEBUFFER,t.COLOR_ATTACHMENT0+K,t.RENDERBUFFER,B.__webglColorRenderbuffer[K])}t.bindRenderbuffer(t.RENDERBUFFER,null),A.depthBuffer&&(B.__webglDepthRenderbuffer=t.createRenderbuffer(),Bi(B.__webglDepthRenderbuffer,A,!0)),i.bindFramebuffer(t.FRAMEBUFFER,null)}}if(ce){i.bindTexture(t.TEXTURE_CUBE_MAP,ne.__webglTexture),nt(t.TEXTURE_CUBE_MAP,b);for(let K=0;K<6;K++)if(b.mipmaps.length>0)for(let $=0;$<b.mipmaps.length;$++)_t(B.__webglFramebuffer[K][$],A,b,t.COLOR_ATTACHMENT0,t.TEXTURE_CUBE_MAP_POSITIVE_X+K,$);else _t(B.__webglFramebuffer[K],A,b,t.COLOR_ATTACHMENT0,t.TEXTURE_CUBE_MAP_POSITIVE_X+K,0);E(b)?_(t.TEXTURE_CUBE_MAP):b.mipmaps.length>0&&t.texParameteri(t.TEXTURE_CUBE_MAP,t.TEXTURE_MAX_LEVEL,b.mipmaps.length-1),i.unbindTexture()}else if(ue){for(let K=0,$=ee.length;K<$;K++){let de=ee[K],D=n.get(de),Q=t.TEXTURE_2D;(A.isWebGL3DRenderTarget||A.isWebGLArrayRenderTarget)&&(Q=A.isWebGL3DRenderTarget?t.TEXTURE_3D:t.TEXTURE_2D_ARRAY),i.bindTexture(Q,D.__webglTexture),nt(Q,de),_t(B.__webglFramebuffer,A,de,t.COLOR_ATTACHMENT0+K,Q,0),E(de)&&_(Q)}i.unbindTexture()}else{let K=t.TEXTURE_2D;if((A.isWebGL3DRenderTarget||A.isWebGLArrayRenderTarget)&&(K=A.isWebGL3DRenderTarget?t.TEXTURE_3D:t.TEXTURE_2D_ARRAY),i.bindTexture(K,ne.__webglTexture),nt(K,b),b.mipmaps.length>0)for(let $=0;$<b.mipmaps.length;$++)_t(B.__webglFramebuffer[$],A,b,t.COLOR_ATTACHMENT0,K,$);else _t(B.__webglFramebuffer,A,b,t.COLOR_ATTACHMENT0,K,0);E(b)?_(K):b.mipmaps.length>0&&t.texParameteri(K,t.TEXTURE_MAX_LEVEL,b.mipmaps.length-1),i.unbindTexture()}A.depthBuffer&&di(A)}function z(A){let b=A.textures;for(let B=0,ne=b.length;B<ne;B++){let ee=b[B];if(E(ee)&&ee.mipmapsAutoUpdate===!0){let ce=T(A),ue=n.get(ee).__webglTexture;i.bindTexture(ce,ue),_(ce),i.unbindTexture()}}}let wi=[];function st(A){if(A.samples>0){if(pe(A)===!1){let b=A.textures,B=A.width,ne=A.height,ee=t.COLOR_BUFFER_BIT,ce=A.stencilBuffer?t.DEPTH_STENCIL_ATTACHMENT:t.DEPTH_ATTACHMENT,ue=n.get(A),K=b.length>1;if(K)for(let de=0;de<b.length;de++)i.bindFramebuffer(t.FRAMEBUFFER,ue.__webglMultisampledFramebuffer),t.framebufferRenderbuffer(t.FRAMEBUFFER,t.COLOR_ATTACHMENT0+de,t.RENDERBUFFER,null),i.bindFramebuffer(t.FRAMEBUFFER,ue.__webglFramebuffer),t.framebufferTexture2D(t.DRAW_FRAMEBUFFER,t.COLOR_ATTACHMENT0+de,t.TEXTURE_2D,null,0);i.bindFramebuffer(t.READ_FRAMEBUFFER,ue.__webglMultisampledFramebuffer),A.texture.mipmaps.length>0?i.bindFramebuffer(t.DRAW_FRAMEBUFFER,ue.__webglFramebuffer[0]):i.bindFramebuffer(t.DRAW_FRAMEBUFFER,ue.__webglFramebuffer);for(let de=0;de<b.length;de++){if(A.resolveDepthBuffer&&(A.depthBuffer&&(ee|=t.DEPTH_BUFFER_BIT),A.stencilBuffer&&A.resolveStencilBuffer&&(ee|=t.STENCIL_BUFFER_BIT)),K){t.framebufferRenderbuffer(t.READ_FRAMEBUFFER,t.COLOR_ATTACHMENT0,t.RENDERBUFFER,ue.__webglColorRenderbuffer[de]);let D=n.get(b[de]).__webglTexture;t.framebufferTexture2D(t.DRAW_FRAMEBUFFER,t.COLOR_ATTACHMENT0,t.TEXTURE_2D,D,0)}t.blitFramebuffer(0,0,B,ne,0,0,B,ne,ee,t.NEAREST),l===!0&&(wi.length=0,wi.push(t.COLOR_ATTACHMENT0+de),A.depthBuffer&&A.storeMultisampledDepthBuffer===!1&&wi.push(ce),t.invalidateFramebuffer(t.READ_FRAMEBUFFER,wi))}if(i.bindFramebuffer(t.READ_FRAMEBUFFER,null),i.bindFramebuffer(t.DRAW_FRAMEBUFFER,null),K)for(let de=0;de<b.length;de++){i.bindFramebuffer(t.FRAMEBUFFER,ue.__webglMultisampledFramebuffer),t.framebufferRenderbuffer(t.FRAMEBUFFER,t.COLOR_ATTACHMENT0+de,t.RENDERBUFFER,ue.__webglColorRenderbuffer[de]);let D=n.get(b[de]).__webglTexture;i.bindFramebuffer(t.FRAMEBUFFER,ue.__webglFramebuffer),t.framebufferTexture2D(t.DRAW_FRAMEBUFFER,t.COLOR_ATTACHMENT0+de,t.TEXTURE_2D,D,0)}i.bindFramebuffer(t.DRAW_FRAMEBUFFER,ue.__webglMultisampledFramebuffer)}else if(A.depthBuffer&&A.storeMultisampledDepthBuffer===!1&&l){let b=A.stencilBuffer?t.DEPTH_STENCIL_ATTACHMENT:t.DEPTH_ATTACHMENT;t.invalidateFramebuffer(t.DRAW_FRAMEBUFFER,[b])}}}function lt(A){return Math.min(s.maxSamples,A.samples)}function pe(A){let b=n.get(A);return A.samples>0&&e.has("WEBGL_multisampled_render_to_texture")===!0&&b.__useRenderToTexture!==!1}function bt(A){let b=o.render.frame;h.get(A)!==b&&(h.set(A,b),A.update())}function De(A,b){let B=A.colorSpace,ne=A.format,ee=A.type;return A.isCompressedTexture===!0||A.isVideoTexture===!0||B!==Nr&&B!==xi&&(Ze.getTransfer(B)===ot?(ne!==ki||ee!==li)&&Ne("WebGLTextures: sRGB encoded textures have to use RGBAFormat and UnsignedByteType."):Fe("WebGLTextures: Unsupported texture color space:",B)),b}function ke(A){return typeof HTMLImageElement<"u"&&A instanceof HTMLImageElement?(c.width=A.naturalWidth||A.width,c.height=A.naturalHeight||A.height):typeof VideoFrame<"u"&&A instanceof VideoFrame?(c.width=A.displayWidth,c.height=A.displayHeight):(c.width=A.width,c.height=A.height),c}this.allocateTextureUnit=Pe,this.resetTextureUnits=J,this.getTextureUnits=ie,this.setTextureUnits=Me,this.setTexture2D=ae,this.setTexture2DArray=ye,this.setTexture3D=xe,this.setTextureCube=se,this.rebindTextures=Ft,this.setupRenderTarget=fi,this.updateRenderTargetMipmap=z,this.updateMultisampleRenderTarget=st,this.setupDepthRenderbuffer=di,this.setupFrameBufferTexture=_t,this.useMultisampledRTT=pe,this.dispose=F}function Vb(t,e){function i(n,s=xi){let r,o=Ze.getTransfer(s);if(n===li)return t.UNSIGNED_BYTE;if(n===Oa)return t.UNSIGNED_SHORT_4_4_4_4;if(n===Ba)return t.UNSIGNED_SHORT_5_5_5_1;if(n===kc)return t.UNSIGNED_INT_5_9_9_9_REV;if(n===Fc)return t.UNSIGNED_INT_10F_11F_11F_REV;if(n===Uc)return t.BYTE;if(n===Nc)return t.SHORT;if(n===pr)return t.UNSIGNED_SHORT;if(n===za)return t.INT;if(n===Ki)return t.UNSIGNED_INT;if(n===$i)return t.FLOAT;if(n===Ot)return t.HALF_FLOAT;if(n===zc)return t.ALPHA;if(n===Oc)return t.RGB;if(n===ki)return t.RGBA;if(n===xn)return t.DEPTH_COMPONENT;if(n===An)return t.DEPTH_STENCIL;if(n===co)return t.RED;if(n===Ha)return t.RED_INTEGER;if(n===es)return t.RG;if(n===Va)return t.RG_INTEGER;if(n===Ga)return t.RGBA_INTEGER;if(n===ho||n===uo||n===fo||n===po)if(o===ot)if(r=e.get("WEBGL_compressed_texture_s3tc_srgb"),r!==null){if(n===ho)return r.COMPRESSED_SRGB_S3TC_DXT1_EXT;if(n===uo)return r.COMPRESSED_SRGB_ALPHA_S3TC_DXT1_EXT;if(n===fo)return r.COMPRESSED_SRGB_ALPHA_S3TC_DXT3_EXT;if(n===po)return r.COMPRESSED_SRGB_ALPHA_S3TC_DXT5_EXT}else return null;else if(r=e.get("WEBGL_compressed_texture_s3tc"),r!==null){if(n===ho)return r.COMPRESSED_RGB_S3TC_DXT1_EXT;if(n===uo)return r.COMPRESSED_RGBA_S3TC_DXT1_EXT;if(n===fo)return r.COMPRESSED_RGBA_S3TC_DXT3_EXT;if(n===po)return r.COMPRESSED_RGBA_S3TC_DXT5_EXT}else return null;if(n===Wa||n===Xa||n===qa||n===Ya)if(r=e.get("WEBGL_compressed_texture_pvrtc"),r!==null){if(n===Wa)return r.COMPRESSED_RGB_PVRTC_4BPPV1_IMG;if(n===Xa)return r.COMPRESSED_RGB_PVRTC_2BPPV1_IMG;if(n===qa)return r.COMPRESSED_RGBA_PVRTC_4BPPV1_IMG;if(n===Ya)return r.COMPRESSED_RGBA_PVRTC_2BPPV1_IMG}else return null;if(n===Za||n===ja||n===Ka||n===$a||n===Ja||n===mo||n===Qa)if(r=e.get("WEBGL_compressed_texture_etc"),r!==null){if(n===Za||n===ja)return o===ot?r.COMPRESSED_SRGB8_ETC2:r.COMPRESSED_RGB8_ETC2;if(n===Ka)return o===ot?r.COMPRESSED_SRGB8_ALPHA8_ETC2_EAC:r.COMPRESSED_RGBA8_ETC2_EAC;if(n===$a)return r.COMPRESSED_R11_EAC;if(n===Ja)return r.COMPRESSED_SIGNED_R11_EAC;if(n===mo)return r.COMPRESSED_RG11_EAC;if(n===Qa)return r.COMPRESSED_SIGNED_RG11_EAC}else return null;if(n===el||n===tl||n===il||n===nl||n===sl||n===rl||n===ol||n===al||n===ll||n===cl||n===hl||n===ul||n===dl||n===fl)if(r=e.get("WEBGL_compressed_texture_astc"),r!==null){if(n===el)return o===ot?r.COMPRESSED_SRGB8_ALPHA8_ASTC_4x4_KHR:r.COMPRESSED_RGBA_ASTC_4x4_KHR;if(n===tl)return o===ot?r.COMPRESSED_SRGB8_ALPHA8_ASTC_5x4_KHR:r.COMPRESSED_RGBA_ASTC_5x4_KHR;if(n===il)return o===ot?r.COMPRESSED_SRGB8_ALPHA8_ASTC_5x5_KHR:r.COMPRESSED_RGBA_ASTC_5x5_KHR;if(n===nl)return o===ot?r.COMPRESSED_SRGB8_ALPHA8_ASTC_6x5_KHR:r.COMPRESSED_RGBA_ASTC_6x5_KHR;if(n===sl)return o===ot?r.COMPRESSED_SRGB8_ALPHA8_ASTC_6x6_KHR:r.COMPRESSED_RGBA_ASTC_6x6_KHR;if(n===rl)return o===ot?r.COMPRESSED_SRGB8_ALPHA8_ASTC_8x5_KHR:r.COMPRESSED_RGBA_ASTC_8x5_KHR;if(n===ol)return o===ot?r.COMPRESSED_SRGB8_ALPHA8_ASTC_8x6_KHR:r.COMPRESSED_RGBA_ASTC_8x6_KHR;if(n===al)return o===ot?r.COMPRESSED_SRGB8_ALPHA8_ASTC_8x8_KHR:r.COMPRESSED_RGBA_ASTC_8x8_KHR;if(n===ll)return o===ot?r.COMPRESSED_SRGB8_ALPHA8_ASTC_10x5_KHR:r.COMPRESSED_RGBA_ASTC_10x5_KHR;if(n===cl)return o===ot?r.COMPRESSED_SRGB8_ALPHA8_ASTC_10x6_KHR:r.COMPRESSED_RGBA_ASTC_10x6_KHR;if(n===hl)return o===ot?r.COMPRESSED_SRGB8_ALPHA8_ASTC_10x8_KHR:r.COMPRESSED_RGBA_ASTC_10x8_KHR;if(n===ul)return o===ot?r.COMPRESSED_SRGB8_ALPHA8_ASTC_10x10_KHR:r.COMPRESSED_RGBA_ASTC_10x10_KHR;if(n===dl)return o===ot?r.COMPRESSED_SRGB8_ALPHA8_ASTC_12x10_KHR:r.COMPRESSED_RGBA_ASTC_12x10_KHR;if(n===fl)return o===ot?r.COMPRESSED_SRGB8_ALPHA8_ASTC_12x12_KHR:r.COMPRESSED_RGBA_ASTC_12x12_KHR}else return null;if(n===pl||n===ml||n===gl)if(r=e.get("EXT_texture_compression_bptc"),r!==null){if(n===pl)return o===ot?r.COMPRESSED_SRGB_ALPHA_BPTC_UNORM_EXT:r.COMPRESSED_RGBA_BPTC_UNORM_EXT;if(n===ml)return r.COMPRESSED_RGB_BPTC_SIGNED_FLOAT_EXT;if(n===gl)return r.COMPRESSED_RGB_BPTC_UNSIGNED_FLOAT_EXT}else return null;if(n===vl||n===yl||n===go||n===xl)if(r=e.get("EXT_texture_compression_rgtc"),r!==null){if(n===vl)return r.COMPRESSED_RED_RGTC1_EXT;if(n===yl)return r.COMPRESSED_SIGNED_RED_RGTC1_EXT;if(n===go)return r.COMPRESSED_RED_GREEN_RGTC2_EXT;if(n===xl)return r.COMPRESSED_SIGNED_RED_GREEN_RGTC2_EXT}else return null;return n===As?t.UNSIGNED_INT_24_8:t[n]!==void 0?t[n]:null}return{convert:i}}var Gb=`
void main() {

	gl_Position = vec4( position, 1.0 );

}`,Wb=`
uniform sampler2DArray depthColor;
uniform float depthWidth;
uniform float depthHeight;

void main() {

	vec2 coord = vec2( gl_FragCoord.x / depthWidth, gl_FragCoord.y / depthHeight );

	if ( coord.x >= 1.0 ) {

		gl_FragDepth = texture( depthColor, vec3( coord.x - 1.0, coord.y, 1 ) ).r;

	} else {

		gl_FragDepth = texture( depthColor, vec3( coord.x, coord.y, 0 ) ).r;

	}

}`,ah=class{constructor(){this.texture=null,this.mesh=null,this.depthNear=0,this.depthFar=0}init(e,i){if(this.texture===null){let n=new Wr(e.texture);(e.depthNear!==i.depthNear||e.depthFar!==i.depthFar)&&(this.depthNear=e.depthNear,this.depthFar=e.depthFar),this.texture=n}}getMesh(e){if(this.texture!==null&&this.mesh===null){let i=e.cameras[0].viewport,n=new ve({vertexShader:Gb,fragmentShader:Wb,uniforms:{depthColor:{value:this.texture},depthWidth:{value:i.z},depthHeight:{value:i.w}}});this.mesh=new qe(new Ct(20,20),n)}return this.mesh}reset(){this.texture=null,this.mesh=null}getDepthTexture(){return this.texture}},lh=class extends Zi{constructor(e,i){super();let n=this,s=null,r=1,o=null,a="local-floor",l=1,c=null,h=null,d=null,u=null,f=null,g=null,y=typeof XRWebGLBinding<"u",m=new ah,p={},x=i.getContextAttributes(),E=null,_=null,T=[],w=[],v=new oe,S=null,I=null,C=new ai;C.viewport=new yt;let U=new ai;U.viewport=new yt;let k=[C,U],O=new La,R=null,F=null;this.cameraAutoUpdate=!0,this.enabled=!1,this.isPresenting=!1,this.getController=function(Z){let ae=T[Z];return ae===void 0&&(ae=new ir,T[Z]=ae),ae.getTargetRaySpace()},this.getControllerGrip=function(Z){let ae=T[Z];return ae===void 0&&(ae=new ir,T[Z]=ae),ae.getGripSpace()},this.getHand=function(Z){let ae=T[Z];return ae===void 0&&(ae=new ir,T[Z]=ae),ae.getHandSpace()};function X(Z){let ae=w.indexOf(Z.inputSource);if(ae===-1)return;let ye=T[ae];ye!==void 0&&(ye.update(Z.inputSource,Z.frame,c||o),ye.dispatchEvent({type:Z.type,data:Z.inputSource}))}function H(){s.removeEventListener("select",X),s.removeEventListener("selectstart",X),s.removeEventListener("selectend",X),s.removeEventListener("squeeze",X),s.removeEventListener("squeezestart",X),s.removeEventListener("squeezeend",X),s.removeEventListener("end",H),s.removeEventListener("inputsourceschange",te);for(let Z=0;Z<T.length;Z++){let ae=w[Z];ae!==null&&(w[Z]=null,T[Z].disconnect(ae))}R=null,F=null,m.reset();for(let Z in p)delete p[Z];if(e.setRenderTarget(E),f=null,u=null,d=null,s=null,_=null,Pe.stop(),n.isPresenting=!1,e.setPixelRatio(S),e.setSize(v.width,v.height,!1),I!==null){let Z=I.camera;Z.fov=I.fov,Z.zoom=I.zoom,Z.updateProjectionMatrix(),I=null}n.dispatchEvent({type:"sessionend"})}this.setFramebufferScaleFactor=function(Z){r=Z,n.isPresenting===!0&&Ne("WebXRManager: Cannot change framebuffer scale while presenting.")},this.setReferenceSpaceType=function(Z){a=Z,n.isPresenting===!0&&Ne("WebXRManager: Cannot change reference space type while presenting.")},this.getReferenceSpace=function(){return c||o},this.setReferenceSpace=function(Z){c=Z},this.getBaseLayer=function(){return u!==null?u:f},this.getBinding=function(){return d===null&&y&&(d=new XRWebGLBinding(s,i)),d},this.getFrame=function(){return g},this.getSession=function(){return s},this.setSession=async function(Z){if(s=Z,s!==null){if(E=e.getRenderTarget(),s.addEventListener("select",X),s.addEventListener("selectstart",X),s.addEventListener("selectend",X),s.addEventListener("squeeze",X),s.addEventListener("squeezestart",X),s.addEventListener("squeezeend",X),s.addEventListener("end",H),s.addEventListener("inputsourceschange",te),x.xrCompatible!==!0&&await i.makeXRCompatible(),S=e.getPixelRatio(),e.getSize(v),y&&"createProjectionLayer"in XRWebGLBinding.prototype){let ye=null,xe=null,se=null;x.depth&&(se=x.stencil?i.DEPTH24_STENCIL8:i.DEPTH_COMPONENT24,ye=x.stencil?An:xn,xe=x.stencil?As:Ki);let Te={colorFormat:i.RGBA8,depthFormat:se,scaleFactor:r};d=this.getBinding(),u=d.createProjectionLayer(Te),s.updateRenderState({layers:[u]}),e.setPixelRatio(1),e.setSize(u.textureWidth,u.textureHeight,!1),_=new Rt(u.textureWidth,u.textureHeight,{format:ki,type:li,depthTexture:new wn(u.textureWidth,u.textureHeight,xe,void 0,void 0,void 0,void 0,void 0,void 0,ye),stencilBuffer:x.stencil,colorSpace:e.outputColorSpace,samples:x.antialias?4:0,resolveDepthBuffer:u.ignoreDepthValues===!1,resolveStencilBuffer:u.ignoreDepthValues===!1,storeMultisampledDepthBuffer:u.ignoreDepthValues===!1,storeMultisampledStencilBuffer:u.ignoreDepthValues===!1})}else{let ye={antialias:x.antialias,alpha:!0,depth:x.depth,stencil:x.stencil,framebufferScaleFactor:r};f=new XRWebGLLayer(s,i,ye),s.updateRenderState({baseLayer:f}),e.setPixelRatio(1),e.setSize(f.framebufferWidth,f.framebufferHeight,!1),_=new Rt(f.framebufferWidth,f.framebufferHeight,{format:ki,type:li,colorSpace:e.outputColorSpace,stencilBuffer:x.stencil,resolveDepthBuffer:f.ignoreDepthValues===!1,resolveStencilBuffer:f.ignoreDepthValues===!1,storeMultisampledDepthBuffer:f.ignoreDepthValues===!1,storeMultisampledStencilBuffer:f.ignoreDepthValues===!1})}_.isXRRenderTarget=!0,this.setFoveation(l),c=null,o=await s.requestReferenceSpace(a),Pe.setContext(s),Pe.start(),n.isPresenting=!0,n.dispatchEvent({type:"sessionstart"})}},this.getEnvironmentBlendMode=function(){if(s!==null)return s.environmentBlendMode},this.getDepthTexture=function(){return m.getDepthTexture()};function te(Z){for(let ae=0;ae<Z.removed.length;ae++){let ye=Z.removed[ae],xe=w.indexOf(ye);xe>=0&&(w[xe]=null,T[xe].disconnect(ye))}for(let ae=0;ae<Z.added.length;ae++){let ye=Z.added[ae],xe=w.indexOf(ye);if(xe===-1){for(let Te=0;Te<T.length;Te++)if(Te>=w.length){w.push(ye),xe=Te;break}else if(w[Te]===null){w[Te]=ye,xe=Te;break}if(xe===-1)break}let se=T[xe];se&&se.connect(ye)}}function q(Z,ae){ae===null?Z.matrixWorld.copy(Z.matrix):Z.matrixWorld.multiplyMatrices(ae.matrixWorld,Z.matrix),Z.matrixWorldInverse.copy(Z.matrixWorld).invert()}this.updateCamera=function(Z){if(s===null)return;let ae=Z.near,ye=Z.far;m.texture!==null&&(m.depthNear>0&&(ae=m.depthNear),m.depthFar>0&&(ye=m.depthFar)),O.near=U.near=C.near=ae,O.far=U.far=C.far=ye,(R!==O.near||F!==O.far)&&(s.updateRenderState({depthNear:O.near,depthFar:O.far}),R=O.near,F=O.far),O.layers.mask=Z.layers.mask|6,C.layers.mask=O.layers.mask&-5,U.layers.mask=O.layers.mask&-3;let xe=Z.parent,se=O.cameras;q(O,xe);for(let Te=0;Te<se.length;Te++)q(se[Te],xe);O.projectionMatrix.copy(C.projectionMatrix),O.projectionMatrixInverse.copy(C.projectionMatrixInverse),I===null&&Z.isPerspectiveCamera&&(I={camera:Z,fov:Z.fov,zoom:Z.zoom}),J(Z,O,xe)};function J(Z,ae,ye){ye===null?Z.matrix.copy(ae.matrixWorld):(Z.matrix.copy(ye.matrixWorld),Z.matrix.invert(),Z.matrix.multiply(ae.matrixWorld)),Z.matrix.decompose(Z.position,Z.quaternion,Z.scale),Z.updateMatrixWorld(!0),Z.projectionMatrix.copy(ae.projectionMatrix),Z.projectionMatrixInverse.copy(ae.projectionMatrixInverse),Z.isPerspectiveCamera&&(Z.fov=Qs*2*Math.atan(1/Z.projectionMatrix.elements[5]),Z.zoom=1)}this.getCamera=function(){return O},this.getFoveation=function(){if(!(u===null&&f===null))return l},this.setFoveation=function(Z){l=Z,u!==null&&(u.fixedFoveation=Z),f!==null&&f.fixedFoveation!==void 0&&(f.fixedFoveation=Z)},this.hasDepthSensing=function(){return m.texture!==null},this.getDepthSensingMesh=function(){return m.getMesh(O)},this.getCameraTexture=function(Z){return p[Z]};let ie=null;function Me(Z,ae){if(h=ae.getViewerPose(c||o),g=ae,h!==null){let ye=h.views;f!==null&&(e.setRenderTargetFramebuffer(_,f.framebuffer),e.setRenderTarget(_));let xe=!1;ye.length!==O.cameras.length&&(O.cameras.length=0,xe=!0);for(let Le=0;Le<ye.length;Le++){let nt=ye[Le],ut=null;if(f!==null)ut=f.getViewport(nt);else{let Dt=d.getViewSubImage(u,nt);ut=Dt.viewport,Le===0&&(e.setRenderTargetTextures(_,Dt.colorTexture,Dt.depthStencilTexture),e.setRenderTarget(_))}let Ye=k[Le];Ye===void 0&&(Ye=new ai,Ye.layers.enable(Le),Ye.viewport=new yt,k[Le]=Ye),Ye.matrix.fromArray(nt.transform.matrix),Ye.matrix.decompose(Ye.position,Ye.quaternion,Ye.scale),Ye.projectionMatrix.fromArray(nt.projectionMatrix),Ye.projectionMatrixInverse.copy(Ye.projectionMatrix).invert(),Ye.viewport.set(ut.x,ut.y,ut.width,ut.height),Le===0&&(O.matrix.copy(Ye.matrix),O.matrix.decompose(O.position,O.quaternion,O.scale)),xe===!0&&O.cameras.push(Ye)}let se=s.enabledFeatures;if(se&&se.includes("depth-sensing")&&s.depthUsage=="gpu-optimized"&&y){d=n.getBinding();let Le=d.getDepthInformation(ye[0]);Le&&Le.isValid&&Le.texture&&m.init(Le,s.renderState)}if(se&&se.includes("camera-access")&&y){e.state.unbindTexture(),d=n.getBinding();for(let Le=0;Le<ye.length;Le++){let nt=ye[Le].camera;if(nt){let ut=p[nt];ut||(ut=new Wr,p[nt]=ut);let Ye=d.getCameraImage(nt);ut.sourceTexture=Ye}}}}for(let ye=0;ye<T.length;ye++){let xe=w[ye],se=T[ye];xe!==null&&se!==void 0&&se.update(xe,ae,c||o)}ie&&ie(Z,ae),ae.detectedPlanes&&n.dispatchEvent({type:"planesdetected",data:ae}),g=null}let Pe=new df;Pe.setAnimationLoop(Me),this.setAnimationLoop=function(Z){ie=Z},this.dispose=function(){}}},Xb=new at,Sf=new Oe;Sf.set(-1,0,0,0,1,0,0,0,1);function qb(t,e){function i(m,p){m.matrixAutoUpdate===!0&&m.updateMatrix(),p.value.copy(m.matrix)}function n(m,p){p.color.getRGB(m.fogColor.value,jc(t)),p.isFog?(m.fogNear.value=p.near,m.fogFar.value=p.far):p.isFogExp2&&(m.fogDensity.value=p.density)}function s(m,p,x,E,_){p.isNodeMaterial?p.uniformsNeedUpdate=!1:p.isMeshBasicMaterial?r(m,p):p.isMeshLambertMaterial?(r(m,p),p.envMap&&(m.envMapIntensity.value=p.envMapIntensity)):p.isMeshToonMaterial?(r(m,p),d(m,p)):p.isMeshPhongMaterial?(r(m,p),h(m,p),p.envMap&&(m.envMapIntensity.value=p.envMapIntensity)):p.isMeshStandardMaterial?(r(m,p),u(m,p),p.isMeshPhysicalMaterial&&f(m,p,_)):p.isMeshMatcapMaterial?(r(m,p),g(m,p)):p.isMeshDepthMaterial?r(m,p):p.isMeshDistanceMaterial?(r(m,p),y(m,p)):p.isMeshNormalMaterial?r(m,p):p.isLineBasicMaterial?(o(m,p),p.isLineDashedMaterial&&a(m,p)):p.isPointsMaterial?l(m,p,x,E):p.isSpriteMaterial?c(m,p):p.isShadowMaterial?(m.color.value.copy(p.color),m.opacity.value=p.opacity):p.isShaderMaterial&&(p.uniformsNeedUpdate=!1)}function r(m,p){m.opacity.value=p.opacity,p.color&&m.diffuse.value.copy(p.color),p.emissive&&m.emissive.value.copy(p.emissive).multiplyScalar(p.emissiveIntensity),p.map&&(m.map.value=p.map,i(p.map,m.mapTransform)),p.alphaMap&&(m.alphaMap.value=p.alphaMap,i(p.alphaMap,m.alphaMapTransform)),p.bumpMap&&(m.bumpMap.value=p.bumpMap,i(p.bumpMap,m.bumpMapTransform),m.bumpScale.value=p.bumpScale,p.side===ei&&(m.bumpScale.value*=-1)),p.normalMap&&(m.normalMap.value=p.normalMap,i(p.normalMap,m.normalMapTransform),m.normalScale.value.copy(p.normalScale),p.side===ei&&m.normalScale.value.negate()),p.displacementMap&&(m.displacementMap.value=p.displacementMap,i(p.displacementMap,m.displacementMapTransform),m.displacementScale.value=p.displacementScale,m.displacementBias.value=p.displacementBias),p.emissiveMap&&(m.emissiveMap.value=p.emissiveMap,i(p.emissiveMap,m.emissiveMapTransform)),p.specularMap&&(m.specularMap.value=p.specularMap,i(p.specularMap,m.specularMapTransform)),p.alphaTest>0&&(m.alphaTest.value=p.alphaTest);let x=e.get(p),E=x.envMap,_=x.envMapRotation;E&&(m.envMap.value=E,m.envMapRotation.value.setFromMatrix4(Xb.makeRotationFromEuler(_)).transpose(),E.isCubeTexture&&E.isRenderTargetTexture===!1&&m.envMapRotation.value.premultiply(Sf),m.reflectivity.value=p.reflectivity,m.ior.value=p.ior,m.refractionRatio.value=p.refractionRatio),p.lightMap&&(m.lightMap.value=p.lightMap,m.lightMapIntensity.value=p.lightMapIntensity,i(p.lightMap,m.lightMapTransform)),p.aoMap&&(m.aoMap.value=p.aoMap,m.aoMapIntensity.value=p.aoMapIntensity,i(p.aoMap,m.aoMapTransform))}function o(m,p){m.diffuse.value.copy(p.color),m.opacity.value=p.opacity,p.map&&(m.map.value=p.map,i(p.map,m.mapTransform))}function a(m,p){m.dashSize.value=p.dashSize,m.totalSize.value=p.dashSize+p.gapSize,m.scale.value=p.scale}function l(m,p,x,E){m.diffuse.value.copy(p.color),m.opacity.value=p.opacity,m.size.value=p.size*x,m.scale.value=E*.5,p.map&&(m.map.value=p.map,i(p.map,m.uvTransform)),p.alphaMap&&(m.alphaMap.value=p.alphaMap,i(p.alphaMap,m.alphaMapTransform)),p.alphaTest>0&&(m.alphaTest.value=p.alphaTest)}function c(m,p){m.diffuse.value.copy(p.color),m.opacity.value=p.opacity,m.rotation.value=p.rotation,p.map&&(m.map.value=p.map,i(p.map,m.mapTransform)),p.alphaMap&&(m.alphaMap.value=p.alphaMap,i(p.alphaMap,m.alphaMapTransform)),p.alphaTest>0&&(m.alphaTest.value=p.alphaTest)}function h(m,p){m.specular.value.copy(p.specular),m.shininess.value=Math.max(p.shininess,1e-4)}function d(m,p){p.gradientMap&&(m.gradientMap.value=p.gradientMap)}function u(m,p){m.metalness.value=p.metalness,p.metalnessMap&&(m.metalnessMap.value=p.metalnessMap,i(p.metalnessMap,m.metalnessMapTransform)),m.roughness.value=p.roughness,p.roughnessMap&&(m.roughnessMap.value=p.roughnessMap,i(p.roughnessMap,m.roughnessMapTransform)),p.envMap&&(m.envMapIntensity.value=p.envMapIntensity)}function f(m,p,x){m.ior.value=p.ior,p.diffuseRoughness>0&&(m.diffuseRoughness.value=p.diffuseRoughness,p.diffuseRoughnessMap&&(m.diffuseRoughnessMap.value=p.diffuseRoughnessMap,i(p.diffuseRoughnessMap,m.diffuseRoughnessMapTransform))),p.sheen>0&&(m.sheenColor.value.copy(p.sheenColor).multiplyScalar(p.sheen),m.sheenRoughness.value=p.sheenRoughness,p.sheenColorMap&&(m.sheenColorMap.value=p.sheenColorMap,i(p.sheenColorMap,m.sheenColorMapTransform)),p.sheenRoughnessMap&&(m.sheenRoughnessMap.value=p.sheenRoughnessMap,i(p.sheenRoughnessMap,m.sheenRoughnessMapTransform))),p.clearcoat>0&&(m.clearcoat.value=p.clearcoat,m.clearcoatRoughness.value=p.clearcoatRoughness,p.clearcoatMap&&(m.clearcoatMap.value=p.clearcoatMap,i(p.clearcoatMap,m.clearcoatMapTransform)),p.clearcoatRoughnessMap&&(m.clearcoatRoughnessMap.value=p.clearcoatRoughnessMap,i(p.clearcoatRoughnessMap,m.clearcoatRoughnessMapTransform)),p.clearcoatNormalMap&&(m.clearcoatNormalMap.value=p.clearcoatNormalMap,i(p.clearcoatNormalMap,m.clearcoatNormalMapTransform),m.clearcoatNormalScale.value.copy(p.clearcoatNormalScale),p.side===ei&&m.clearcoatNormalScale.value.negate())),p.dispersion>0&&(m.dispersion.value=p.dispersion),p.retroreflectivity>0&&(m.retroreflectivity.value=p.retroreflectivity),p.iridescence>0&&(m.iridescence.value=p.iridescence,m.iridescenceIOR.value=p.iridescenceIOR,m.iridescenceThicknessMinimum.value=p.iridescenceThicknessMinimum,m.iridescenceThicknessMaximum.value=p.iridescenceThicknessMaximum,p.iridescenceMap&&(m.iridescenceMap.value=p.iridescenceMap,i(p.iridescenceMap,m.iridescenceMapTransform)),p.iridescenceThicknessMap&&(m.iridescenceThicknessMap.value=p.iridescenceThicknessMap,i(p.iridescenceThicknessMap,m.iridescenceThicknessMapTransform))),p.transmission>0&&(m.transmission.value=p.transmission,m.transmissionSamplerMap.value=x.texture,m.transmissionSamplerSize.value.set(x.width,x.height),p.transmissionMap&&(m.transmissionMap.value=p.transmissionMap,i(p.transmissionMap,m.transmissionMapTransform)),m.thickness.value=p.thickness,p.thicknessMap&&(m.thicknessMap.value=p.thicknessMap,i(p.thicknessMap,m.thicknessMapTransform)),m.attenuationDistance.value=p.attenuationDistance,m.attenuationColor.value.copy(p.attenuationColor)),p.anisotropy>0&&(m.anisotropyVector.value.set(p.anisotropy*Math.cos(p.anisotropyRotation),p.anisotropy*Math.sin(p.anisotropyRotation)),p.anisotropyMap&&(m.anisotropyMap.value=p.anisotropyMap,i(p.anisotropyMap,m.anisotropyMapTransform))),m.specularIntensity.value=p.specularIntensity,m.specularColor.value.copy(p.specularColor),p.specularColorMap&&(m.specularColorMap.value=p.specularColorMap,i(p.specularColorMap,m.specularColorMapTransform)),p.specularIntensityMap&&(m.specularIntensityMap.value=p.specularIntensityMap,i(p.specularIntensityMap,m.specularIntensityMapTransform))}function g(m,p){p.matcap&&(m.matcap.value=p.matcap)}function y(m,p){let x=e.get(p).light;m.referencePosition.value.setFromMatrixPosition(x.matrixWorld),m.nearDistance.value=x.shadow.camera.near,m.farDistance.value=x.shadow.camera.far}return{refreshFogUniforms:n,refreshMaterialUniforms:s}}function Yb(t,e,i,n){let s={},r={};function o(x,E){let _=E.program;n.uniformBlockBinding(x,_,s[x.id])}function a(x,E){let _=s[x.id];_===void 0&&(g(x),_=l(x),s[x.id]=_,x.addEventListener("dispose",m));let T=E.program;n.updateUBOMapping(x,T);let w=e.render.frame;r[x.id]!==w&&(c(x),r[x.id]=w)}function l(x){let E=t.createBuffer(),_=x.__size,T=x.usage;return t.bindBuffer(t.UNIFORM_BUFFER,E),t.bufferData(t.UNIFORM_BUFFER,_,T),t.bindBuffer(t.UNIFORM_BUFFER,null),E}function c(x){let E=s[x.id],_=x.uniforms,T=x.__cache;t.bindBuffer(t.UNIFORM_BUFFER,E);for(let w=0,v=_.length;w<v;w++){let S=_[w];if(Array.isArray(S))for(let I=0,C=S.length;I<C;I++)h(S[I],w,I,T);else h(S,w,0,T)}t.bindBuffer(t.UNIFORM_BUFFER,null)}function h(x,E,_,T){if(u(x,E,_,T)===!0){let w=x.__offset,v=x.value;if(Array.isArray(v)){let S=0;for(let I=0;I<v.length;I++){let C=v[I],U=y(C,!0);d(C,x.__data,S),S+=U.storage/Float32Array.BYTES_PER_ELEMENT}}else d(v,x.__data,0);t.bufferSubData(t.UNIFORM_BUFFER,w,x.__data)}}function d(x,E,_){typeof x=="number"||typeof x=="boolean"?E[_]=x:x.isMatrix3?(E[_]=x.elements[0],E[_+1]=x.elements[1],E[_+2]=x.elements[2],E[_+3]=0,E[_+4]=x.elements[3],E[_+5]=x.elements[4],E[_+6]=x.elements[5],E[_+7]=0,E[_+8]=x.elements[6],E[_+9]=x.elements[7],E[_+10]=x.elements[8],E[_+11]=0):ArrayBuffer.isView(x)?E.set(x.subarray(0,E.length-_),_):x.toArray(E,_)}function u(x,E,_,T){let w=x.value,v=E+"_"+_;if(Array.isArray(w)){T[v]===void 0&&(T[v]=[]);let S=T[v],I=!1;for(let C=0;C<w.length;C++)f(w[C],S,C)===!0&&(I=!0);return I}return f(w,T,v)}function f(x,E,_){if(E[_]===void 0)return typeof x=="number"||typeof x=="boolean"?E[_]=x:ArrayBuffer.isView(x)?E[_]=x.slice():E[_]=x.clone(),!0;{let T=E[_];if(typeof x=="number"||typeof x=="boolean"){if(T!==x)return E[_]=x,!0}else{if(ArrayBuffer.isView(x))return!0;if(T.equals(x)===!1)return T.copy(x),!0}}return!1}function g(x){let E=x.uniforms,_=0,T=16;for(let v=0,S=E.length;v<S;v++){let I=Array.isArray(E[v])?E[v]:[E[v]];for(let C=0,U=I.length;C<U;C++){let k=I[C],O=Array.isArray(k.value)?k.value:[k.value],R=Array.isArray(E[v])||Array.isArray(k.value),F=_;for(let H=0,te=O.length;H<te;H++){let q=O[H],J=y(q,R),ie=_%T,Me=ie%J.boundary,Pe=ie+Me;_+=Me,Pe!==0&&T-Pe<J.storage&&(_+=T-Pe),H===0&&(F=_),_+=J.storage}let X=k.type==="int"?Int32Array:k.type==="uint"?Uint32Array:Float32Array;k.__data=new X((_-F)/Float32Array.BYTES_PER_ELEMENT),k.__offset=F}}let w=_%T;return w>0&&(_+=T-w),x.__size=_,x.__cache={},this}function y(x,E){let _={boundary:0,storage:0};return typeof x=="number"||typeof x=="boolean"?(_.boundary=4,_.storage=4):x.isVector2?(_.boundary=8,_.storage=8):x.isVector3||x.isColor?(_.boundary=16,_.storage=12):x.isVector4?(_.boundary=16,_.storage=16):x.isMatrix3?(_.boundary=16,_.storage=48):x.isMatrix4?(_.boundary=16,_.storage=64):x.isTexture?Ne("WebGLRenderer: Texture samplers can not be part of an uniforms group."):ArrayBuffer.isView(x)?(_.boundary=16,_.storage=x.byteLength):Ne("WebGLRenderer: Unsupported uniform value type.",x),E===!0&&(_.boundary=16,_.storage=Math.ceil(_.storage/16)*16),_}function m(x){let E=x.target;E.removeEventListener("dispose",m),t.deleteBuffer(s[E.id]),delete s[E.id],delete r[E.id]}function p(){for(let x in s)t.deleteBuffer(s[x]);s={},r={}}return{bind:o,update:a,dispose:p}}var Zb=new Uint16Array([12469,15057,12620,14925,13266,14620,13807,14376,14323,13990,14545,13625,14713,13328,14840,12882,14931,12528,14996,12233,15039,11829,15066,11525,15080,11295,15085,10976,15082,10705,15073,10495,13880,14564,13898,14542,13977,14430,14158,14124,14393,13732,14556,13410,14702,12996,14814,12596,14891,12291,14937,11834,14957,11489,14958,11194,14943,10803,14921,10506,14893,10278,14858,9960,14484,14039,14487,14025,14499,13941,14524,13740,14574,13468,14654,13106,14743,12678,14818,12344,14867,11893,14889,11509,14893,11180,14881,10751,14852,10428,14812,10128,14765,9754,14712,9466,14764,13480,14764,13475,14766,13440,14766,13347,14769,13070,14786,12713,14816,12387,14844,11957,14860,11549,14868,11215,14855,10751,14825,10403,14782,10044,14729,9651,14666,9352,14599,9029,14967,12835,14966,12831,14963,12804,14954,12723,14936,12564,14917,12347,14900,11958,14886,11569,14878,11247,14859,10765,14828,10401,14784,10011,14727,9600,14660,9289,14586,8893,14508,8533,15111,12234,15110,12234,15104,12216,15092,12156,15067,12010,15028,11776,14981,11500,14942,11205,14902,10752,14861,10393,14812,9991,14752,9570,14682,9252,14603,8808,14519,8445,14431,8145,15209,11449,15208,11451,15202,11451,15190,11438,15163,11384,15117,11274,15055,10979,14994,10648,14932,10343,14871,9936,14803,9532,14729,9218,14645,8742,14556,8381,14461,8020,14365,7603,15273,10603,15272,10607,15267,10619,15256,10631,15231,10614,15182,10535,15118,10389,15042,10167,14963,9787,14883,9447,14800,9115,14710,8665,14615,8318,14514,7911,14411,7507,14279,7198,15314,9675,15313,9683,15309,9712,15298,9759,15277,9797,15229,9773,15166,9668,15084,9487,14995,9274,14898,8910,14800,8539,14697,8234,14590,7790,14479,7409,14367,7067,14178,6621,15337,8619,15337,8631,15333,8677,15325,8769,15305,8871,15264,8940,15202,8909,15119,8775,15022,8565,14916,8328,14804,8009,14688,7614,14569,7287,14448,6888,14321,6483,14088,6171,15350,7402,15350,7419,15347,7480,15340,7613,15322,7804,15287,7973,15229,8057,15148,8012,15046,7846,14933,7611,14810,7357,14682,7069,14552,6656,14421,6316,14251,5948,14007,5528,15356,5942,15356,5977,15353,6119,15348,6294,15332,6551,15302,6824,15249,7044,15171,7122,15070,7050,14949,6861,14818,6611,14679,6349,14538,6067,14398,5651,14189,5311,13935,4958,15359,4123,15359,4153,15356,4296,15353,4646,15338,5160,15311,5508,15263,5829,15188,6042,15088,6094,14966,6001,14826,5796,14678,5543,14527,5287,14377,4985,14133,4586,13869,4257,15360,1563,15360,1642,15358,2076,15354,2636,15341,3350,15317,4019,15273,4429,15203,4732,15105,4911,14981,4932,14836,4818,14679,4621,14517,4386,14359,4156,14083,3795,13808,3437,15360,122,15360,137,15358,285,15355,636,15344,1274,15322,2177,15281,2765,15215,3223,15120,3451,14995,3569,14846,3567,14681,3466,14511,3305,14344,3121,14037,2800,13753,2467,15360,0,15360,1,15359,21,15355,89,15346,253,15325,479,15287,796,15225,1148,15133,1492,15008,1749,14856,1882,14685,1886,14506,1783,14324,1608,13996,1398,13702,1183]),rn=null;function jb(){return rn===null&&(rn=new nr(Zb,16,16,es,Ot),rn.name="DFG_LUT",rn.minFilter=Mt,rn.magFilter=Mt,rn.wrapS=Ti,rn.wrapT=Ti,rn.generateMipmaps=!1,rn.needsUpdate=!0),rn}var Tl=class{constructor(e={}){let{canvas:i=Nd(),context:n=null,depth:s=!0,stencil:r=!1,alpha:o=!1,antialias:a=!1,premultipliedAlpha:l=!0,preserveDrawingBuffer:c=!1,powerPreference:h="default",failIfMajorPerformanceCaveat:d=!1,reversedDepthBuffer:u=!1,outputBufferType:f=li}=e;this.isWebGLRenderer=!0;let g;if(n!==null){if(typeof WebGLRenderingContext<"u"&&n instanceof WebGLRenderingContext)throw new Error("THREE.WebGLRenderer: WebGL 1 is not supported since r163.");g=n.getContextAttributes().alpha}else g=o;let y=f,m=new Set([Ga,Va,Ha]),p=new Set([li,Ki,pr,As,Oa,Ba]),x=new Uint32Array(4),E=new Int32Array(4),_={textures:[],min:[],max:[],resolution:[]},T=null,w=null,v=[],S=[],I=null;this.domElement=i,this.debug={checkShaderErrors:!0,diagnostics:{keywords:!1},onShaderError:null},this.autoClear=!0,this.autoClearColor=!0,this.autoClearDepth=!0,this.autoClearStencil=!0,this.sortObjects=!0,this.clippingPlanes=[],this.localClippingEnabled=!1,this.toneMapping=Gi,this.toneMappingExposure=1,this.transmissionResolutionScale=1;let C=this,U=!1,k=null,O=null,R=null,F=null;this._outputColorSpace=mi;let X=0,H=0,te=null,q=-1,J=null,ie=new yt,Me=new yt,Pe=null,Z=new L(0),ae=0,ye=i.width,xe=i.height,se=1,Te=null,ze=null,Le=new yt(0,0,ye,xe),nt=new yt(0,0,ye,xe),ut=!1,Ye=new qn,Dt=new ma,Et=!1,ii=!1,_t=new at,Bi=new P,At=new yt,di={background:null,fog:null,environment:null,overrideMaterial:null,isScene:!0},Ft=!1;function fi(){return te===null?se:1}let z=n;function wi(M,N){return i.getContext(M,N)}let st,lt,pe,bt,De,ke,A,b,B,ne,ee,ce,ue,K,$,de,D,Q,j,fe,le,he,Ie;try{let M={alpha:!0,depth:s,stencil:r,antialias:a,premultipliedAlpha:l,preserveDrawingBuffer:c,powerPreference:h,failIfMajorPerformanceCaveat:d};if("setAttribute"in i&&i.setAttribute("data-engine",`three.js r${"187"}`),i.addEventListener("webglcontextlost",Ue,!1),i.addEventListener("webglcontextrestored",Ge,!1),i.addEventListener("webglcontextcreationerror",_e,!1),z===null){let N="webgl2";if(z=wi(N,M),z===null)throw wi(N)?new Error("THREE.WebGLRenderer: Error creating WebGL context with your selected attributes."):new Error("THREE.WebGLRenderer: Error creating WebGL context.")}We()}catch(M){throw i.removeEventListener("webglcontextlost",Ue,!1),i.removeEventListener("webglcontextrestored",Ge,!1),i.removeEventListener("webglcontextcreationerror",_e,!1),Fe("WebGLRenderer: "+M.message),M}function We(){st=new o_(z),st.init(),le=new Vb(z,st),lt=new jx(z,st,e,le),pe=new Bb(z,st),lt.reversedDepthBuffer&&u&&pe.buffers.depth.setReversed(!0),O=z.createFramebuffer(),R=z.createFramebuffer(),F=z.createFramebuffer(),bt=new c_(z),De=new Eb,ke=new Hb(z,st,pe,De,lt,le,bt),A=new r_(C),b=new uv(z),he=new Yx(z,b),B=new a_(z,b,bt,he),ne=new u_(z,B,b,he,bt),Q=new h_(z,lt,ke),$=new Kx(De),ee=new Tb(C,A,st,lt,he,$),ce=new qb(C,De),ue=new Rb,K=new Ub(st),D=new qx(C,A,pe,ne,g,l),de=new Ob(C,ne,lt),Ie=new Yb(z,bt,lt,pe),j=new Zx(z,st,bt),fe=new l_(z,st,bt),bt.programs=ee.programs,C.capabilities=lt,C.extensions=st,C.properties=De,C.renderLists=ue,C.shadowMap=de,C.state=pe,C.info=bt}y!==li&&(I=new f_(y,i.width,i.height,a,s,r));let re=new lh(C,z);this.xr=re,this.getContext=function(){return z},this.getContextAttributes=function(){return z.getContextAttributes()},this.forceContextLoss=function(){let M=st.get("WEBGL_lose_context");M&&M.loseContext()},this.forceContextRestore=function(){let M=st.get("WEBGL_lose_context");M&&M.restoreContext()},this.getPixelRatio=function(){return se},this.setPixelRatio=function(M){M!==void 0&&(se=M,this.setSize(ye,xe,!1))},this.getSize=function(M){return M.set(ye,xe)},this.setSize=function(M,N,Y=!0){if(re.isPresenting){Ne("WebGLRenderer: Can't change size while VR device is presenting.");return}ye=M,xe=N,i.width=Math.floor(M*se),i.height=Math.floor(N*se),Y===!0&&(i.style.width=M+"px",i.style.height=N+"px"),I!==null&&I.setSize(i.width,i.height),this.setViewport(0,0,M,N)},this.getDrawingBufferSize=function(M){return M.set(ye*se,xe*se).floor()},this.setDrawingBufferSize=function(M,N,Y){ye=M,xe=N,se=Y,i.width=Math.floor(M*Y),i.height=Math.floor(N*Y),this.setViewport(0,0,M,N)},this.setEffects=function(M){if(y===li){Fe("WebGLRenderer: setEffects() requires outputBufferType set to HalfFloatType or FloatType.");return}if(M){for(let N=0;N<M.length;N++)if(M[N].isOutputPass===!0){Ne("WebGLRenderer: OutputPass is not needed in setEffects(). Tone mapping and color space conversion are applied automatically.");break}}I.setEffects(M||[])},this.getCurrentViewport=function(M){return M.copy(ie)},this.getViewport=function(M){return M.copy(Le)},this.setViewport=function(M,N,Y,V){M.isVector4?Le.set(M.x,M.y,M.z,M.w):Le.set(M,N,Y,V),pe.viewport(ie.copy(Le).multiplyScalar(fi()).round())},this.getScissor=function(M){return M.copy(nt)},this.setScissor=function(M,N,Y,V){M.isVector4?nt.set(M.x,M.y,M.z,M.w):nt.set(M,N,Y,V),pe.scissor(Me.copy(nt).multiplyScalar(fi()).round())},this.getScissorTest=function(){return ut},this.setScissorTest=function(M){pe.setScissorTest(ut=M)},this.setOpaqueSort=function(M){Te=M},this.setTransparentSort=function(M){ze=M},this.getClearColor=function(M){return M.copy(D.getClearColor())},this.setClearColor=function(){D.setClearColor(...arguments)},this.getClearAlpha=function(){return D.getClearAlpha()},this.setClearAlpha=function(){D.setClearAlpha(...arguments)},this.clear=function(M=!0,N=!0,Y=!0){let V=0;if(M){let G=!1;if(te!==null){let ge=te.texture.format;G=m.has(ge)}if(G){let ge=te.texture.type,Ee=p.has(ge),me=D.getClearColor(),we=D.getClearAlpha(),Ce=me.r,He=me.g,Qe=me.b;Ee?(x[0]=Ce,x[1]=He,x[2]=Qe,x[3]=we,z.clearBufferuiv(z.COLOR,0,x)):(E[0]=Ce,E[1]=He,E[2]=Qe,E[3]=we,z.clearBufferiv(z.COLOR,0,E))}else V|=z.COLOR_BUFFER_BIT}N&&(V|=z.DEPTH_BUFFER_BIT,this.state.buffers.depth.setMask(!0)),Y&&(V|=z.STENCIL_BUFFER_BIT,this.state.buffers.stencil.setMask(4294967295)),V!==0&&z.clear(V)},this.clearColor=function(){this.clear(!0,!1,!1)},this.clearDepth=function(){this.clear(!1,!0,!1)},this.clearStencil=function(){this.clear(!1,!1,!0)},this.setNodesHandler=function(M){M.setRenderer(this),k=M},this.dispose=function(){i.removeEventListener("webglcontextlost",Ue,!1),i.removeEventListener("webglcontextrestored",Ge,!1),i.removeEventListener("webglcontextcreationerror",_e,!1),D.dispose(),ue.dispose(),K.dispose(),ke.dispose(),De.dispose(),A.dispose(),ne.dispose(),B.dispose(),he.dispose(),Ie.dispose(),ee.dispose(),re.dispose(),re.removeEventListener("sessionstart",mu),re.removeEventListener("sessionend",gu),fs.stop()};function Ue(M){M.preventDefault(),Xc("WebGLRenderer: Context Lost."),U=!0}function Ge(){Xc("WebGLRenderer: Context Restored."),U=!1;let M=bt.autoReset,N=de.enabled,Y=de.autoUpdate,V=de.needsUpdate,G=de.type;We(),bt.autoReset=M,de.enabled=N,de.autoUpdate=Y,de.needsUpdate=V,de.type=G}function _e(M){Fe("WebGLRenderer: A WebGL context could not be created. Reason: ",M.statusMessage)}function pt(M){let N=M.target;N.removeEventListener("dispose",pt),Wt(N)}function Wt(M){Ln(M),De.remove(M)}function Ln(M){let N=De.get(M).programs;N!==void 0&&(N.forEach(function(Y){ee.releaseProgram(Y)}),M.isShaderMaterial&&ee.releaseShaderCache(M))}this.renderBufferDirect=function(M,N,Y,V,G,ge){N===null&&(N=di);let Ee=G.isMesh&&G.matrixWorld.determinantAffine()<0,me=a0(M,N,Y,V,G);pe.setMaterial(V,Ee);let we=Y.index,Ce=1;if(V.wireframe===!0){if(we=B.getWireframeAttribute(Y),we===void 0)return;Ce=2}let He=Y.drawRange,Qe=Y.attributes.position,Ae=He.start*Ce,et=(He.start+He.count)*Ce;ge!==null&&(Ae=Math.max(Ae,ge.start*Ce),et=Math.min(et,(ge.start+ge.count)*Ce)),we!==null?(Ae=Math.max(Ae,0),et=Math.min(et,we.count)):Qe!=null&&(Ae=Math.max(Ae,0),et=Math.min(et,Qe.count));let Lt=et-Ae;if(Lt<0||Lt===1/0)return;he.setup(G,V,me,Y,we);let vt,gt=j;if(we!==null&&(vt=b.get(we),gt=fe,gt.setIndex(vt)),G.isMesh)V.wireframe===!0?(pe.setLineWidth(V.wireframeLinewidth*fi()),gt.setMode(z.LINES)):gt.setMode(z.TRIANGLES);else if(G.isLine){let ni=V.linewidth;ni===void 0&&(ni=1),pe.setLineWidth(ni*fi()),G.isLineSegments?gt.setMode(z.LINES):G.isLineLoop?gt.setMode(z.LINE_LOOP):gt.setMode(z.LINE_STRIP)}else G.isPoints?gt.setMode(z.POINTS):G.isSprite&&gt.setMode(z.TRIANGLES);if(G.isBatchedMesh)if(st.get("WEBGL_multi_draw"))gt.renderMultiDraw(G._multiDrawStarts,G._multiDrawCounts,G._multiDrawCount);else{let ni=G._multiDrawStarts,Re=G._multiDrawCounts,pi=G._multiDrawCount,ct=we?b.get(we).bytesPerElement:1,ps=De.get(V).currentProgram.getUniforms();for(let si=0;si<pi;si++)ps.setValue(z,"_gl_DrawID",si),gt.render(ni[si]/ct,Re[si])}else if(G.isInstancedMesh)gt.renderInstances(Ae,Lt,G.count);else if(Y.isInstancedBufferGeometry){let ni=Y._maxInstanceCount!==void 0?Y._maxInstanceCount:1/0,Re=Math.min(Y.instanceCount,ni);gt.renderInstances(Ae,Lt,Re)}else gt.render(Ae,Lt)};function pu(M,N,Y,V){k!==null&&M.isNodeMaterial&&k.setObject(V,M),Et===!0&&$.setState(M,Y,!1),M.transparent===!0&&M.side===jt&&M.forceSinglePass===!1?(M.side=ei,M.needsUpdate=!0,Ar(M,N,V),M.side=sn,M.needsUpdate=!0,Ar(M,N,V),M.side=jt):Ar(M,N,V)}this.compile=function(M,N,Y=null){Y===null&&(Y=M),k!==null&&k.renderStart(M,N,Y),w=K.get(Y),w.init(N),S.push(w),Y.traverseVisible(function(G){G.isLight&&G.layers.test(N.layers)&&(w.pushLight(G),G.castShadow&&w.pushShadow(G))}),M!==Y&&M.traverseVisible(function(G){G.isLight&&G.layers.test(N.layers)&&(w.pushLight(G),G.castShadow&&w.pushShadow(G))}),w.setupLights(),k!==null&&k.updateLights(w.state.lightsArray),ii=this.localClippingEnabled,Et=$.init(this.clippingPlanes,ii),Et===!0&&$.setGlobalState(this.clippingPlanes,N),k!==null&&de.render(w.state.shadowsArray,Y,N);let V=new Set;return M.traverse(function(G){if(!(G.isMesh||G.isPoints||G.isLine||G.isSprite))return;let ge=G.material;if(ge)if(Array.isArray(ge))for(let Ee=0;Ee<ge.length;Ee++){let me=ge[Ee];pu(me,Y,N,G),V.add(me)}else pu(ge,Y,N,G),V.add(ge)}),w=S.pop(),k!==null&&k.renderEnd(),V},this.compileAsync=function(M,N,Y=null){let V=this.compile(M,N,Y);return new Promise(G=>{function ge(){if(V.forEach(function(Ee){let we=De.get(Ee).currentProgram;(we===void 0||we.isReady())&&V.delete(Ee)}),V.size===0){G(M);return}setTimeout(ge,10)}st.get("KHR_parallel_shader_compile")!==null?ge():setTimeout(ge,10)})};let Yl=null;function r0(M){Yl&&Yl(M)}function mu(){fs.stop()}function gu(){fs.start()}let fs=new df;fs.setAnimationLoop(r0),typeof self<"u"&&fs.setContext(self),this.setAnimationLoop=function(M){Yl=M,re.setAnimationLoop(M),M===null?fs.stop():fs.start()},re.addEventListener("sessionstart",mu),re.addEventListener("sessionend",gu),this.render=function(M,N){if(N!==void 0&&N.isCamera!==!0){Fe("WebGLRenderer.render: camera is not an instance of THREE.Camera.");return}if(U===!0)return;k!==null&&k.renderStart(M,N);let Y=re.enabled===!0&&re.isPresenting===!0,V=I!==null&&(te===null||Y)&&I.begin(C,te);if(M.matrixWorldAutoUpdate===!0&&M.updateMatrixWorld(),N.parent===null&&N.matrixWorldAutoUpdate===!0&&N.updateMatrixWorld(),re.enabled===!0&&re.isPresenting===!0&&(I===null||I.isCompositing()===!1)&&(re.cameraAutoUpdate===!0&&re.updateCamera(N),N=re.getCamera()),M.isScene===!0&&M.onBeforeRender(C,M,N,te),w=K.get(M,S.length),w.init(N),w.state.textureUnits=ke.getTextureUnits(),S.push(w),_t.multiplyMatrices(N.projectionMatrix,N.matrixWorldInverse),N.isArrayCamera?Dt.setFromArrayCamera(N):Ye.setFromProjectionMatrix(_t,Vi,N.reversedDepth),ii=this.localClippingEnabled,Et=$.init(this.clippingPlanes,ii),T=ue.get(M,v.length),T.init(),v.push(T),this.info.render.frame++,re.enabled===!0&&re.isPresenting===!0){let Ee=C.xr.getDepthSensingMesh();Ee!==null&&Zl(Ee,N,-1/0,C.sortObjects)}Zl(M,N,0,C.sortObjects),T.finish(),k!==null&&k.updateLights(w.state.lightsArray),C.sortObjects===!0&&T.sort(Te,ze),Ft=re.enabled===!1||re.isPresenting===!1||re.hasDepthSensing()===!1,Ft&&D.addToRenderList(T,M),this.info.autoReset===!0&&this.info.reset(),Et===!0&&$.beginShadows();let G=w.state.shadowsArray;if(de.render(G,M,N),Et===!0&&$.endShadows(),(V&&I.hasRenderPass())===!1){let Ee=T.opaque,me=T.transmissive;if(w.setupLights(),N.isArrayCamera){let we=N.cameras;if(me.length>0)for(let Ce=0,He=we.length;Ce<He;Ce++){let Qe=we[Ce];yu(Ee,me,M,Qe)}Ft&&D.render(M);for(let Ce=0,He=we.length;Ce<He;Ce++){let Qe=we[Ce];vu(T,M,Qe,Qe.viewport)}}else me.length>0&&yu(Ee,me,M,N),Ft&&D.render(M),vu(T,M,N)}te!==null&&H===0&&(ke.updateMultisampleRenderTarget(te),ke.updateRenderTargetMipmap(te)),V&&I.end(C),M.isScene===!0&&M.onAfterRender(C,M,N),he.resetDefaultState(),q=-1,J=null,S.pop(),S.length>0?(w=S[S.length-1],ke.setTextureUnits(w.state.textureUnits),Et===!0&&$.setGlobalState(C.clippingPlanes,w.state.camera)):w=null,v.pop(),v.length>0?T=v[v.length-1]:T=null,k!==null&&k.renderEnd()};function Zl(M,N,Y,V){if(M.visible===!1)return;if(M.layers.test(N.layers)){if(M.isGroup)Y=M.renderOrder;else if(M.isLOD)M.autoUpdate===!0&&M.update(N);else if(M.isLight)w.pushLight(M),M.castShadow&&w.pushShadow(M);else if(M.isSprite){let Ee=N.isArrayCamera?Dt:Ye;if(!M.frustumCulled||M.intersectsFrustum(Ee)){V&&At.setFromMatrixPosition(M.matrixWorld).applyMatrix4(_t);let me=ne.update(M),we=M.material;we.visible&&T.push(M,me,we,Y,At.z,null,N)}}else if(M.isMesh||M.isLine||M.isPoints){let Ee=N.isArrayCamera?Dt:Ye;if(!M.frustumCulled||M.intersectsFrustum(Ee)){let me=ne.update(M),we=M.material;if(V&&(M.boundingSphere!==void 0?(M.boundingSphere===null&&M.computeBoundingSphere(),At.copy(M.boundingSphere.center)):(me.boundingSphere===null&&me.computeBoundingSphere(),At.copy(me.boundingSphere.center)),At.applyMatrix4(M.matrixWorld).applyMatrix4(_t)),Array.isArray(we)){let Ce=me.groups;for(let He=0,Qe=Ce.length;He<Qe;He++){let Ae=Ce[He],et=we[Ae.materialIndex];et&&et.visible&&T.push(M,me,et,Y,At.z,Ae,N)}}else we.visible&&T.push(M,me,we,Y,At.z,null,N)}}}let ge=M.children;for(let Ee=0,me=ge.length;Ee<me;Ee++)Zl(ge[Ee],N,Y,V)}function vu(M,N,Y,V){let{opaque:G,transmissive:ge,transparent:Ee}=M;w.setupLightsView(Y),Et===!0&&$.setGlobalState(C.clippingPlanes,Y),V&&pe.viewport(ie.copy(V)),G.length>0&&Co(G,N,Y),ge.length>0&&Co(ge,N,Y),Ee.length>0&&Co(Ee,N,Y),pe.buffers.depth.setTest(!0),pe.buffers.depth.setMask(!0),pe.buffers.color.setMask(!0),pe.setPolygonOffset(!1)}function yu(M,N,Y,V){if((Y.isScene===!0?Y.overrideMaterial:null)!==null)return;if(w.state.transmissionRenderTarget[V.id]===void 0){let Ae=st.has("EXT_color_buffer_half_float")||st.has("EXT_color_buffer_float");w.state.transmissionRenderTarget[V.id]=new Rt(1,1,{generateMipmaps:!0,type:Ae?Ot:li,minFilter:yi,samples:Math.max(4,lt.samples),stencilBuffer:r,resolveDepthBuffer:!1,resolveStencilBuffer:!1,storeMultisampledDepthBuffer:!1,storeMultisampledStencilBuffer:!1,colorSpace:Ze.workingColorSpace})}let ge=w.state.transmissionRenderTarget[V.id],Ee=V.viewport||ie;ge.setSize(Ee.z*C.transmissionResolutionScale,Ee.w*C.transmissionResolutionScale);let me=C.getRenderTarget(),we=C.getActiveCubeFace(),Ce=C.getActiveMipmapLevel();C.setRenderTarget(ge),C.getClearColor(Z),ae=C.getClearAlpha(),ae<1&&C.setClearColor(16777215,.5),C.clear(),Ft&&D.render(Y);let He=C.toneMapping;C.toneMapping=Gi;let Qe=V.viewport;if(V.viewport!==void 0&&(V.viewport=void 0),w.setupLightsView(V),Et===!0&&$.setGlobalState(C.clippingPlanes,V),Co(M,Y,V),ke.updateMultisampleRenderTarget(ge),ke.updateRenderTargetMipmap(ge),st.has("WEBGL_multisampled_render_to_texture")===!1){let Ae=!1;for(let et=0,Lt=N.length;et<Lt;et++){let vt=N[et],{object:gt,geometry:ni,material:Re,group:pi}=vt;if(Re.side===jt&&gt.layers.test(V.layers)){let ct=Re.side;Re.side=ei,Re.needsUpdate=!0,xu(gt,Y,V,ni,Re,pi),Re.side=ct,Re.needsUpdate=!0,Ae=!0}}Ae===!0&&(ke.updateMultisampleRenderTarget(ge),ke.updateRenderTargetMipmap(ge))}C.setRenderTarget(me,we,Ce),C.setClearColor(Z,ae),Qe!==void 0&&(V.viewport=Qe),C.toneMapping=He}function Co(M,N,Y){let V=N.isScene===!0?N.overrideMaterial:null;for(let G=0,ge=M.length;G<ge;G++){let Ee=M[G],{object:me,geometry:we,group:Ce}=Ee,He=Ee.material;He.allowOverride===!0&&V!==null&&(He=V),me.layers.test(Y.layers)&&xu(me,N,Y,we,He,Ce)}}function xu(M,N,Y,V,G,ge){k!==null&&G.isNodeMaterial&&k.setObject(M,G),M.onBeforeRender(C,N,Y,V,G,ge),M.modelViewMatrix.multiplyMatrices(Y.matrixWorldInverse,M.matrixWorld),M.normalMatrix.getNormalMatrix(M.modelViewMatrix),G.onBeforeRender(C,N,Y,V,M,ge),G.transparent===!0&&G.side===jt&&G.forceSinglePass===!1?(G.side=ei,G.needsUpdate=!0,C.renderBufferDirect(Y,N,V,G,M,ge),G.side=sn,G.needsUpdate=!0,C.renderBufferDirect(Y,N,V,G,M,ge),G.side=jt):C.renderBufferDirect(Y,N,V,G,M,ge),M.onAfterRender(C,N,Y,V,G,ge)}function _u(M){let N=0;for(let Y of M)Y.texture!==null&&N++;return N}function Ar(M,N,Y){N.isScene!==!0&&(N=di);let V=De.get(M),G=w.state.lights,ge=w.state.shadowsArray,Ee=G.state.version,me=ee.getParameters(M,G.state,ge,N,Y,w.state.lightProbeGridArray),we=ee.getProgramCacheKey(me),Ce=V.programs;V.environment=M.isMeshStandardMaterial||M.isMeshLambertMaterial||M.isMeshPhongMaterial?N.environment:null,V.fog=N.fog;let He=M.isMeshStandardMaterial||M.isMeshLambertMaterial&&!M.envMap||M.isMeshPhongMaterial&&!M.envMap;V.envMap=A.get(M.envMap||V.environment,He),V.envMapRotation=V.environment!==null&&M.envMap===null?N.environmentRotation:M.envMapRotation,Ce===void 0&&(M.addEventListener("dispose",pt),Ce=new Map,V.programs=Ce,V.programVariants=new Map);let Qe=Ce.get(we);if(Qe!==void 0){if(V.currentProgram===Qe&&V.lightsStateVersion===Ee)return Su(M,me),Qe}else me.uniforms=ee.getUniforms(M),k!==null&&M.isNodeMaterial&&k.build(M,Y,me),M.onBeforeCompile(me,C),Qe=ee.acquireProgram(me,we),Ce.set(we,Qe),V.uniforms=me.uniforms;let Ae=V.uniforms;return(!M.isShaderMaterial&&!M.isRawShaderMaterial||M.clipping===!0)&&(Ae.clippingPlanes=$.uniform),Su(M,me),V.needsLights=c0(M),V.lightsStateVersion=Ee,V.needsLights&&(Ae.ambientLightColor.value=G.state.ambient,Ae.lightProbe.value=G.state.probe,Ae.sunLights.value=G.state.sun,Ae.sunLightShadows.value=G.state.sunShadow,Ae.directionalLights.value=G.state.directional,Ae.directionalLightShadows.value=G.state.directionalShadow,Ae.spotLights.value=G.state.spot,Ae.spotLightShadows.value=G.state.spotShadow,Ae.rectAreaLights.value=G.state.rectArea,Ae.ltc_1.value=G.state.rectAreaLTC1,Ae.ltc_2.value=G.state.rectAreaLTC2,Ae.pointLights.value=G.state.point,Ae.pointLightShadows.value=G.state.pointShadow,Ae.hemisphereLights.value=G.state.hemi,Ae.sunShadowMatrix.value=G.state.sunShadowMatrix,Ae.sunShadowCascade.value=G.state.sunShadowCascade,Ae.directionalShadowMatrix.value=G.state.directionalShadowMatrix,Ae.spotLightMatrix.value=G.state.spotLightMatrix,Ae.spotLightMap.value=G.state.spotLightMap,Ae.pointShadowMatrix.value=G.state.pointShadowMatrix),V.numLightProbeGrids=_u(w.state.lightProbeGridArray),V.currentProgram=Qe,V.uniformsList=null,Qe}function o0(M,N,Y,V,G){let ge=De.get(M),Ee=ge.currentProgram.id+","+V+","+G,me=ge.programVariants.get(Ee);return me===void 0?(me=Ar(M,N,Y),ge.programVariants.set(Ee,me)):(ge.currentProgram=me,ge.uniformsList=null,ge.outputColorSpace=V,ge.toneMapping=G),me}function bu(M){if(M.uniformsList===null){let N=M.currentProgram.getUniforms();M.uniformsList=gr.seqWithValue(N.seq,M.uniforms)}return M.uniformsList}function Su(M,N){let Y=De.get(M);Y.outputColorSpace=N.outputColorSpace,Y.batching=N.batching,Y.batchingColor=N.batchingColor,Y.instancing=N.instancing,Y.instancingColor=N.instancingColor,Y.instancingMorph=N.instancingMorph,Y.skinning=N.skinning,Y.morphTargets=N.morphTargets,Y.morphNormals=N.morphNormals,Y.morphColors=N.morphColors,Y.morphTargetsCount=N.morphTargetsCount,Y.numClippingPlanes=N.numClippingPlanes,Y.numIntersection=N.numClipIntersection,Y.vertexAlphas=N.vertexAlphas,Y.vertexTangents=N.vertexTangents,Y.toneMapping=N.toneMapping}function a0(M,N,Y,V,G){N.isScene!==!0&&(N=di),ke.resetTextureUnits();let ge=N.fog,Ee=V.isMeshStandardMaterial||V.isMeshLambertMaterial||V.isMeshPhongMaterial?N.environment:null,me=te===null?C.outputColorSpace:te.isXRRenderTarget===!0?te.texture.colorSpace:Ze.workingColorSpace,we=V.isMeshStandardMaterial||V.isMeshLambertMaterial&&!V.envMap||V.isMeshPhongMaterial&&!V.envMap,Ce=A.get(V.envMap||Ee,we),He=V.vertexColors===!0&&!!Y.attributes.color&&Y.attributes.color.itemSize===4,Qe=!!Y.attributes.tangent&&(!!V.normalMap||V.anisotropy>0),Ae=!!Y.morphAttributes.position,et=!!Y.morphAttributes.normal,Lt=!!Y.morphAttributes.color,vt=Gi;V.toneMapped&&(te===null||te.isXRRenderTarget===!0)&&(vt=C.toneMapping);let gt=Y.morphAttributes.position||Y.morphAttributes.normal||Y.morphAttributes.color,ni=gt!==void 0?gt.length:0,Re=De.get(V),pi=w.state.lights;if(Et===!0&&(ii===!0||M!==J)){let wt=M===J&&V.id===q;$.setState(V,M,wt)}let ct=!1,ps=!1;V.version===Re.__version?Re.needsLights&&Re.lightsStateVersion!==pi.state.version||G.isBatchedMesh&&Re.batching===!1||!G.isBatchedMesh&&Re.batching===!0||G.isBatchedMesh&&Re.batchingColor===!0&&G._colorsTexture===null||G.isBatchedMesh&&Re.batchingColor===!1&&G._colorsTexture!==null||G.isInstancedMesh&&Re.instancing===!1||!G.isInstancedMesh&&Re.instancing===!0||G.isSkinnedMesh&&Re.skinning===!1||!G.isSkinnedMesh&&Re.skinning===!0||G.isInstancedMesh&&Re.instancingColor===!0&&G.instanceColor===null||G.isInstancedMesh&&Re.instancingColor===!1&&G.instanceColor!==null||G.isInstancedMesh&&Re.instancingMorph===!0&&G.morphTexture===null||G.isInstancedMesh&&Re.instancingMorph===!1&&G.morphTexture!==null||Re.envMap!==Ce||V.fog===!0&&Re.fog!==ge||Re.numClippingPlanes!==void 0&&(Re.numClippingPlanes!==$.numPlanes||Re.numIntersection!==$.numIntersection)||Re.vertexAlphas!==He||Re.vertexTangents!==Qe||Re.morphTargets!==Ae||Re.morphNormals!==et||Re.morphColors!==Lt||Re.morphTargetsCount!==ni||Re.numLightProbeGrids!==_u(w.state.lightProbeGridArray)?ct=!0:(Re.outputColorSpace!==me||Re.toneMapping!==vt)&&(ps=!0):(ct=!0,Re.__version=V.version);let si=Re.currentProgram;(ct===!0||ps===!0)&&(si=ps===!0?o0(V,N,G,me,vt):Ar(V,N,G),k&&V.isNodeMaterial&&k.onUpdateProgram(V,si,Re));let Po=!1,Un=!1,ms=!1,tt=si.getUniforms(),Jt=Re.uniforms;if(pe.useProgram(si.program)&&(Po=!0,Un=!0,ms=!0),V.id!==q&&(q=V.id,Un=!0),Po||J!==M){pe.buffers.depth.getReversed()&&M.reversedDepth!==!0&&(M._reversedDepth=!0,M.updateProjectionMatrix()),tt.setValue(z,"projectionMatrix",M.projectionMatrix),tt.setValue(z,"viewMatrix",M.matrixWorldInverse);let Xt=tt.map.cameraPosition;Xt!==void 0&&Xt.setValue(z,Bi.setFromMatrixPosition(M.matrixWorld)),lt.logarithmicDepthBuffer&&tt.setValue(z,"logDepthBufFC",2/(Math.log(M.far+1)/Math.LN2)),(V.isMeshPhongMaterial||V.isMeshToonMaterial||V.isMeshLambertMaterial||V.isMeshBasicMaterial||V.isMeshStandardMaterial||V.isShaderMaterial)&&tt.setValue(z,"isOrthographic",M.isOrthographicCamera===!0),J!==M&&(J=M,Un=!0,ms=!0)}if(Re.needsLights&&(pi.state.sunShadowMap.length>0&&tt.setValue(z,"sunShadowMap",pi.state.sunShadowMap,ke),pi.state.directionalShadowMap.length>0&&tt.setValue(z,"directionalShadowMap",pi.state.directionalShadowMap,ke),pi.state.spotShadowMap.length>0&&tt.setValue(z,"spotShadowMap",pi.state.spotShadowMap,ke),pi.state.pointShadowMap.length>0&&tt.setValue(z,"pointShadowMap",pi.state.pointShadowMap,ke)),G.isSkinnedMesh){tt.setOptional(z,G,"bindMatrix"),tt.setOptional(z,G,"bindMatrixInverse");let wt=G.skeleton;wt&&(wt.boneTexture===null&&wt.computeBoneTexture(),tt.setValue(z,"boneTexture",wt.boneTexture,ke))}G.isBatchedMesh&&(tt.setOptional(z,G,"batchingTexture"),tt.setValue(z,"batchingTexture",G._matricesTexture,ke),tt.setOptional(z,G,"batchingIdTexture"),tt.setValue(z,"batchingIdTexture",G._indirectTexture,ke),tt.setOptional(z,G,"batchingColorTexture"),G._colorsTexture!==null&&tt.setValue(z,"batchingColorTexture",G._colorsTexture,ke));let Wi=Y.morphAttributes;if((Wi.position!==void 0||Wi.normal!==void 0||Wi.color!==void 0)&&Q.update(G,Y,si),(Un||Re.receiveShadow!==G.receiveShadow)&&(Re.receiveShadow=G.receiveShadow,tt.setValue(z,"receiveShadow",G.receiveShadow)),(V.isMeshStandardMaterial||V.isMeshLambertMaterial||V.isMeshPhongMaterial)&&V.envMap===null&&N.environment!==null&&(Jt.envMapIntensity.value=N.environmentIntensity),Jt.dfgLUT!==void 0&&(Jt.dfgLUT.value=jb()),Un){if(tt.setValue(z,"toneMappingExposure",C.toneMappingExposure),Re.needsLights&&l0(Jt,ms),ge&&V.fog===!0&&ce.refreshFogUniforms(Jt,ge),ce.refreshMaterialUniforms(Jt,V,se,xe,w.state.transmissionRenderTarget[M.id]),Re.needsLights&&Re.numLightProbeGrids>0){let wt=_,Xt=0;for(let hn of w.state.lightProbeGridArray)hn.texture!==null&&(wt.textures[Xt]=hn.texture,wt.min[Xt]=hn.boundingBox.min,wt.max[Xt]=hn.boundingBox.max,wt.resolution[Xt]=hn.resolution,Xt++);for(let hn in wt)wt[hn].length=Xt;Jt.probesSH.value=wt.textures,Jt.probesMin.value=wt.min,Jt.probesMax.value=wt.max,Jt.probesResolution.value=wt.resolution}gr.upload(z,bu(Re),Jt,ke)}if(V.isShaderMaterial&&V.uniformsNeedUpdate===!0&&(gr.upload(z,bu(Re),Jt,ke),V.uniformsNeedUpdate=!1),V.isSpriteMaterial&&tt.setValue(z,"center",G.center),tt.setValue(z,"modelViewMatrix",G.modelViewMatrix),tt.setValue(z,"normalMatrix",G.normalMatrix),tt.setValue(z,"modelMatrix",G.matrixWorld),V.uniformsGroups!==void 0){let wt=V.uniformsGroups;for(let Xt=0,hn=wt.length;Xt<hn;Xt++){let wu=wt[Xt];Ie.update(wu,si),Ie.bind(wu,si)}}return si}function l0(M,N){M.ambientLightColor.needsUpdate=N,M.lightProbe.needsUpdate=N,M.sunLights.needsUpdate=N,M.sunLightShadows.needsUpdate=N,M.directionalLights.needsUpdate=N,M.directionalLightShadows.needsUpdate=N,M.pointLights.needsUpdate=N,M.pointLightShadows.needsUpdate=N,M.spotLights.needsUpdate=N,M.spotLightShadows.needsUpdate=N,M.rectAreaLights.needsUpdate=N,M.hemisphereLights.needsUpdate=N}function c0(M){return M.isMeshLambertMaterial||M.isMeshToonMaterial||M.isMeshPhongMaterial||M.isMeshStandardMaterial||M.isShadowMaterial||M.isShaderMaterial&&M.lights===!0}this.getActiveCubeFace=function(){return X},this.getActiveMipmapLevel=function(){return H},this.getRenderTarget=function(){return te},this.setRenderTargetTextures=function(M,N,Y){let V=De.get(M);V.__autoAllocateDepthBuffer=M.resolveDepthBuffer===!1,V.__autoAllocateDepthBuffer===!1&&(V.__useRenderToTexture=!1),De.get(M.texture).__webglTexture=N,De.get(M.depthTexture).__webglTexture=V.__autoAllocateDepthBuffer?void 0:Y,V.__hasExternalTextures=!0},this.setRenderTargetFramebuffer=function(M,N){let Y=De.get(M);Y.__webglFramebuffer=N,Y.__useDefaultFramebuffer=N===void 0},this.setRenderTarget=function(M,N=0,Y=0){te=M,X=N,H=Y;let V=null,G=!1,ge=!1;if(M){let me=De.get(M);if(me.__useDefaultFramebuffer!==void 0){pe.bindFramebuffer(z.FRAMEBUFFER,me.__webglFramebuffer),ie.copy(M.viewport),Me.copy(M.scissor),Pe=M.scissorTest,pe.viewport(ie),pe.scissor(Me),pe.setScissorTest(Pe),q=-1;return}else if(me.__webglFramebuffer===void 0)ke.setupRenderTarget(M);else if(me.__hasExternalTextures)ke.rebindTextures(M,De.get(M.texture).__webglTexture,De.get(M.depthTexture).__webglTexture);else if(M.depthBuffer){let He=M.depthTexture;if(me.__boundDepthTexture!==He){if(He!==null&&De.has(He)&&(M.width!==He.image.width||M.height!==He.image.height))throw new Error("THREE.WebGLRenderer: Attached DepthTexture is initialized to the incorrect size.");ke.setupDepthRenderbuffer(M)}}let we=M.texture;(we.isData3DTexture||we.isDataArrayTexture||we.isCompressedArrayTexture)&&(ge=!0);let Ce=De.get(M).__webglFramebuffer;M.isWebGLCubeRenderTarget?(Array.isArray(Ce[N])?V=Ce[N][Y]:V=Ce[N],G=!0):M.samples>0&&ke.useMultisampledRTT(M)===!1?V=De.get(M).__webglMultisampledFramebuffer:Array.isArray(Ce)?V=Ce[Y]:V=Ce,ie.copy(M.viewport),Me.copy(M.scissor),Pe=M.scissorTest}else ie.copy(Le).multiplyScalar(se).floor(),Me.copy(nt).multiplyScalar(se).floor(),Pe=ut;if(Y!==0&&(V=O),pe.bindFramebuffer(z.FRAMEBUFFER,V)&&pe.drawBuffers(M,V),pe.viewport(ie),pe.scissor(Me),pe.setScissorTest(Pe),G){let me=De.get(M.texture);z.framebufferTexture2D(z.FRAMEBUFFER,z.COLOR_ATTACHMENT0,z.TEXTURE_CUBE_MAP_POSITIVE_X+N,me.__webglTexture,Y)}else if(ge){let me=N;for(let we=0;we<M.textures.length;we++){let Ce=De.get(M.textures[we]);z.framebufferTextureLayer(z.FRAMEBUFFER,z.COLOR_ATTACHMENT0+we,Ce.__webglTexture,Y,me)}}else if(M!==null&&Y!==0){let me=De.get(M.texture);z.framebufferTexture2D(z.FRAMEBUFFER,z.COLOR_ATTACHMENT0,z.TEXTURE_2D,me.__webglTexture,Y)}q=-1};function Mu(M){let N=De.get(M);return(N.__readFormat!==M.format||N.__readType!==M.type)&&(N.__readFormat=M.format,N.__readType=M.type,N.__formatReadable=lt.textureFormatReadable(M.format),N.__typeReadable=lt.textureTypeReadable(M.type)),N}this.readRenderTargetPixels=function(M,N,Y,V,G,ge,Ee,me=0){if(!(M&&M.isWebGLRenderTarget)){Fe("WebGLRenderer.readRenderTargetPixels: renderTarget is not THREE.WebGLRenderTarget.");return}let we=De.get(M).__webglFramebuffer;if(M.isWebGLCubeRenderTarget&&Ee!==void 0&&(we=we[Ee],Array.isArray(we)&&(we=we[0])),we){pe.bindFramebuffer(z.FRAMEBUFFER,we);try{let Ce=M.textures[me],He=Ce.format,Qe=Ce.type;M.textures.length>1&&z.readBuffer(z.COLOR_ATTACHMENT0+me);let Ae=Mu(Ce);if(Ae.__formatReadable===!1){Fe("WebGLRenderer.readRenderTargetPixels: renderTarget is not in RGBA or implementation defined format.");return}if(Ae.__typeReadable===!1){Fe("WebGLRenderer.readRenderTargetPixels: renderTarget is not in UnsignedByteType or implementation defined type.");return}N>=0&&N<=M.width-V&&Y>=0&&Y<=M.height-G&&z.readPixels(N,Y,V,G,le.convert(He),le.convert(Qe),ge)}finally{let Ce=te!==null?De.get(te).__webglFramebuffer:null;pe.bindFramebuffer(z.FRAMEBUFFER,Ce)}}},this.readRenderTargetPixelsAsync=async function(M,N,Y,V,G,ge,Ee,me=0){if(!(M&&M.isWebGLRenderTarget))throw new Error("THREE.WebGLRenderer.readRenderTargetPixels: renderTarget is not THREE.WebGLRenderTarget.");let we=De.get(M).__webglFramebuffer;if(M.isWebGLCubeRenderTarget&&Ee!==void 0&&(we=we[Ee],Array.isArray(we)&&(we=we[0])),we)if(N>=0&&N<=M.width-V&&Y>=0&&Y<=M.height-G){pe.bindFramebuffer(z.FRAMEBUFFER,we);let Ce=M.textures[me],He=Ce.format,Qe=Ce.type;M.textures.length>1&&z.readBuffer(z.COLOR_ATTACHMENT0+me);let Ae=Mu(Ce);if(Ae.__formatReadable===!1)throw new Error("THREE.WebGLRenderer.readRenderTargetPixelsAsync: renderTarget is not in RGBA or implementation defined format.");if(Ae.__typeReadable===!1)throw new Error("THREE.WebGLRenderer.readRenderTargetPixelsAsync: renderTarget is not in UnsignedByteType or implementation defined type.");let et=z.createBuffer();z.bindBuffer(z.PIXEL_PACK_BUFFER,et),z.bufferData(z.PIXEL_PACK_BUFFER,ge.byteLength,z.STREAM_READ),z.readPixels(N,Y,V,G,le.convert(He),le.convert(Qe),0),z.bindBuffer(z.PIXEL_PACK_BUFFER,null);let Lt=te!==null?De.get(te).__webglFramebuffer:null;pe.bindFramebuffer(z.FRAMEBUFFER,Lt);let vt=z.fenceSync(z.SYNC_GPU_COMMANDS_COMPLETE,0);return z.flush(),await Fd(z,vt,4),z.bindBuffer(z.PIXEL_PACK_BUFFER,et),z.getBufferSubData(z.PIXEL_PACK_BUFFER,0,ge),z.bindBuffer(z.PIXEL_PACK_BUFFER,null),z.deleteBuffer(et),z.deleteSync(vt),ge}else throw new Error("THREE.WebGLRenderer.readRenderTargetPixelsAsync: requested read bounds are out of range.")},this.copyFramebufferToTexture=function(M,N=null,Y=0){let V=Math.pow(2,-Y),G=Math.floor(M.image.width*V),ge=Math.floor(M.image.height*V),Ee=N!==null?N.x:0,me=N!==null?N.y:0;ke.setTexture2D(M,0),z.copyTexSubImage2D(z.TEXTURE_2D,Y,0,0,Ee,me,G,ge),pe.unbindTexture()},this.copyTextureToTexture=function(M,N,Y=null,V=null,G=0,ge=0){let Ee,me,we,Ce,He,Qe,Ae,et,Lt,vt=M.isCompressedTexture?M.mipmaps[ge]:M.image;if(Y!==null)Ee=Y.max.x-Y.min.x,me=Y.max.y-Y.min.y,we=Y.isBox3?Y.max.z-Y.min.z:1,Ce=Y.min.x,He=Y.min.y,Qe=Y.isBox3?Y.min.z:0;else{let tt=Math.pow(2,-G);Ee=Math.floor(vt.width*tt),me=Math.floor(vt.height*tt),M.isDataArrayTexture?we=vt.depth:M.isData3DTexture?we=Math.floor(vt.depth*tt):we=1,Ce=0,He=0,Qe=0}V!==null?(Ae=V.x,et=V.y,Lt=V.z):(Ae=0,et=0,Lt=0);let gt=le.convert(N.format),ni=le.convert(N.type),Re;N.isData3DTexture?(ke.setTexture3D(N,0),Re=z.TEXTURE_3D):N.isDataArrayTexture||N.isCompressedArrayTexture?(ke.setTexture2DArray(N,0),Re=z.TEXTURE_2D_ARRAY):(ke.setTexture2D(N,0),Re=z.TEXTURE_2D),pe.activeTexture(z.TEXTURE0),pe.pixelStorei(z.UNPACK_FLIP_Y_WEBGL,N.flipY),pe.pixelStorei(z.UNPACK_PREMULTIPLY_ALPHA_WEBGL,N.premultiplyAlpha),pe.pixelStorei(z.UNPACK_ALIGNMENT,N.unpackAlignment);let pi=pe.getParameter(z.UNPACK_ROW_LENGTH),ct=pe.getParameter(z.UNPACK_IMAGE_HEIGHT),ps=pe.getParameter(z.UNPACK_SKIP_PIXELS),si=pe.getParameter(z.UNPACK_SKIP_ROWS),Po=pe.getParameter(z.UNPACK_SKIP_IMAGES);pe.pixelStorei(z.UNPACK_ROW_LENGTH,vt.width),pe.pixelStorei(z.UNPACK_IMAGE_HEIGHT,vt.height),pe.pixelStorei(z.UNPACK_SKIP_PIXELS,Ce),pe.pixelStorei(z.UNPACK_SKIP_ROWS,He),pe.pixelStorei(z.UNPACK_SKIP_IMAGES,Qe);let Un=M.isDataArrayTexture||M.isData3DTexture,ms=N.isDataArrayTexture||N.isData3DTexture;if(M.isDepthTexture){let tt=De.get(M),Jt=De.get(N),Wi=De.get(tt.__renderTarget),wt=De.get(Jt.__renderTarget);pe.bindFramebuffer(z.READ_FRAMEBUFFER,Wi.__webglFramebuffer),pe.bindFramebuffer(z.DRAW_FRAMEBUFFER,wt.__webglFramebuffer);for(let Xt=0;Xt<we;Xt++)Un&&(z.framebufferTextureLayer(z.READ_FRAMEBUFFER,z.COLOR_ATTACHMENT0,De.get(M).__webglTexture,G,Qe+Xt),z.framebufferTextureLayer(z.DRAW_FRAMEBUFFER,z.COLOR_ATTACHMENT0,De.get(N).__webglTexture,ge,Lt+Xt)),z.blitFramebuffer(Ce,He,Ce+Ee,He+me,Ae,et,Ae+Ee,et+me,z.DEPTH_BUFFER_BIT,z.NEAREST);pe.bindFramebuffer(z.READ_FRAMEBUFFER,null),pe.bindFramebuffer(z.DRAW_FRAMEBUFFER,null)}else if(G!==0||M.isRenderTargetTexture||De.has(M)){let tt=De.get(M),Jt=De.get(N);pe.bindFramebuffer(z.READ_FRAMEBUFFER,R),pe.bindFramebuffer(z.DRAW_FRAMEBUFFER,F);for(let Wi=0;Wi<we;Wi++)Un?z.framebufferTextureLayer(z.READ_FRAMEBUFFER,z.COLOR_ATTACHMENT0,tt.__webglTexture,G,Qe+Wi):z.framebufferTexture2D(z.READ_FRAMEBUFFER,z.COLOR_ATTACHMENT0,z.TEXTURE_2D,tt.__webglTexture,G),ms?z.framebufferTextureLayer(z.DRAW_FRAMEBUFFER,z.COLOR_ATTACHMENT0,Jt.__webglTexture,ge,Lt+Wi):z.framebufferTexture2D(z.DRAW_FRAMEBUFFER,z.COLOR_ATTACHMENT0,z.TEXTURE_2D,Jt.__webglTexture,ge),G!==0?z.blitFramebuffer(Ce,He,Ce+Ee,He+me,Ae,et,Ae+Ee,et+me,z.COLOR_BUFFER_BIT,z.NEAREST):ms?z.copyTexSubImage3D(Re,ge,Ae,et,Lt+Wi,Ce,He,Ee,me):z.copyTexSubImage2D(Re,ge,Ae,et,Ce,He,Ee,me);pe.bindFramebuffer(z.READ_FRAMEBUFFER,null),pe.bindFramebuffer(z.DRAW_FRAMEBUFFER,null)}else ms?M.isDataTexture||M.isData3DTexture?z.texSubImage3D(Re,ge,Ae,et,Lt,Ee,me,we,gt,ni,vt.data):N.isCompressedArrayTexture?z.compressedTexSubImage3D(Re,ge,Ae,et,Lt,Ee,me,we,gt,vt.data):z.texSubImage3D(Re,ge,Ae,et,Lt,Ee,me,we,gt,ni,vt):M.isDataTexture?z.texSubImage2D(z.TEXTURE_2D,ge,Ae,et,Ee,me,gt,ni,vt.data):M.isCompressedTexture?z.compressedTexSubImage2D(z.TEXTURE_2D,ge,Ae,et,vt.width,vt.height,gt,vt.data):z.texSubImage2D(z.TEXTURE_2D,ge,Ae,et,Ee,me,gt,ni,vt);pe.pixelStorei(z.UNPACK_ROW_LENGTH,pi),pe.pixelStorei(z.UNPACK_IMAGE_HEIGHT,ct),pe.pixelStorei(z.UNPACK_SKIP_PIXELS,ps),pe.pixelStorei(z.UNPACK_SKIP_ROWS,si),pe.pixelStorei(z.UNPACK_SKIP_IMAGES,Po),ge===0&&N.generateMipmaps===!0&&N.mipmapsAutoUpdate===!0&&z.generateMipmap(Re),pe.unbindTexture()},this.initRenderTarget=function(M){De.get(M).__webglFramebuffer===void 0&&ke.setupRenderTarget(M)},this.initTexture=function(M){M.isCubeTexture?ke.setTextureCube(M,0):M.isData3DTexture?ke.setTexture3D(M,0):M.isDataArrayTexture||M.isCompressedArrayTexture?ke.setTexture2DArray(M,0):ke.setTexture2D(M,0),pe.unbindTexture()},this.resetState=function(){X=0,H=0,te=null,pe.reset(),he.reset()},typeof __THREE_DEVTOOLS__<"u"&&__THREE_DEVTOOLS__.dispatchEvent(new CustomEvent("observe",{detail:this}))}get coordinateSystem(){return Vi}get outputColorSpace(){return this._outputColorSpace}set outputColorSpace(e){this._outputColorSpace=e;let i=this.getContext();i.drawingBufferColorSpace=Ze._getDrawingBufferColorSpace(e),i.unpackColorSpace=Ze._getUnpackColorSpace()}};var Kb={count:8e3,fieldRadius:500,minSize:.6,maxSize:3,twinkleSpeed:1.5,rotationSpeed:3e-4,colorPalette:[new L(8956671),new L(16755455),new L(11206655),new L(16768426),new L(16772812),new L(16777215),new L(16746632),new L(8978312),new L(16777096),new L(8978431)]},Mf=class{scene;renderer;starPoints=null;uniforms=null;config;clock=new ji;disposed=!1;_enabled=!1;constructor(t,e,i){this.scene=t,this.renderer=e,this.config={...Kb,...i}}get enabled(){return this._enabled}enable(){this._enabled||this.disposed||(this._enabled=!0,this.createStarField())}disable(){this._enabled&&(this._enabled=!1,this.removeStarField())}toggle(){this._enabled?this.disable():this.enable()}createStarField(){let t=new ft,{count:e,fieldRadius:i,minSize:n,maxSize:s,colorPalette:r}=this.config,o=new Float32Array(e*3),a=new Float32Array(e*3),l=new Float32Array(e),c=new Float32Array(e);for(let d=0;d<e;d++){let u=d*3,f=Math.acos(-1+2*d/e),g=Math.sqrt(e*Math.PI)*f,y=Math.cbrt(Math.random())*i+100;o[u]=y*Math.sin(f)*Math.cos(g),o[u+1]=y*Math.sin(f)*Math.sin(g),o[u+2]=y*Math.cos(f);let m=r[Math.floor(Math.random()*r.length)].clone();m.multiplyScalar(Math.random()*.7+.3),a[u]=m.r,a[u+1]=m.g,a[u+2]=m.b,l[d]=Be.randFloat(n,s),c[d]=Math.random()*Math.PI*2}t.setAttribute("position",new Ve(o,3)),t.setAttribute("color",new Ve(a,3)),t.setAttribute("size",new Ve(l,1)),t.setAttribute("twinkle",new Ve(c,1)),this.uniforms=this.createUniforms();let h=this.createMaterial();this.starPoints=new Ei(t,h),this.scene.add(this.starPoints)}removeStarField(){this.starPoints&&(this.scene.remove(this.starPoints),this.starPoints.geometry.dispose(),this.starPoints.material.dispose(),this.starPoints=null,this.uniforms=null)}createUniforms(){return{uTime:{value:0},uPixelRatio:{value:this.renderer.getPixelRatio()},uTwinkleSpeed:{value:this.config.twinkleSpeed},uAudioHigh:{value:0}}}createMaterial(){return new ve({uniforms:this.uniforms,vertexShader:`
        attribute float size;
        attribute float twinkle;
        varying vec3 vColor;
        varying float vTwinkle;
        uniform float uTime;
        uniform float uPixelRatio;
        uniform float uTwinkleSpeed;
        uniform float uAudioHigh;
        
        void main() {
          vColor = color;
          vTwinkle = twinkle;
          
          vec4 mvPosition = modelViewMatrix * vec4(position, 1.0);
          
          // Twinkle effect
          float twinkleFactor = 0.5 + 0.5 * sin(uTime * uTwinkleSpeed + twinkle * 6.28);
          twinkleFactor = mix(twinkleFactor, 1.0, uAudioHigh);
          
          gl_PointSize = size * uPixelRatio * twinkleFactor * (300.0 / -mvPosition.z);
          gl_Position = projectionMatrix * mvPosition;
        }
      `,fragmentShader:`
        varying vec3 vColor;
        varying float vTwinkle;
        
        void main() {
          // Soft circular point
          vec2 center = gl_PointCoord - 0.5;
          float dist = length(center);
          if (dist > 0.5) discard;
          
          float alpha = 1.0 - smoothstep(0.0, 0.5, dist);
          alpha *= alpha; // More falloff
          
          gl_FragColor = vec4(vColor, alpha);
        }
      `,transparent:!0,depthWrite:!1,blending:zt,vertexColors:!0})}getTime(){return this.uniforms?.uTime.value??null}update(t){if(!this._enabled||!this.starPoints||!this.uniforms)return;let e=t??this.clock.getDelta(),i=this.clock.getElapsedTime();this.uniforms.uTime.value=i,this.starPoints.rotation.y+=e*this.config.rotationSpeed,this.starPoints.rotation.x+=e*this.config.rotationSpeed*.3}setAudioLevel(t){this.uniforms&&(this.uniforms.uAudioHigh.value=t)}setCount(t){this.config.count=t,this._enabled&&(this.removeStarField(),this.createStarField())}setFieldRadius(t){this.config.fieldRadius=t,this._enabled&&(this.removeStarField(),this.createStarField())}setTwinkleSpeed(t){this.config.twinkleSpeed=t,this.uniforms&&(this.uniforms.uTwinkleSpeed.value=t)}setRotationSpeed(t){this.config.rotationSpeed=t}setMinSize(t){this.config.minSize=t,this._enabled&&(this.removeStarField(),this.createStarField())}setMaxSize(t){this.config.maxSize=t,this._enabled&&(this.removeStarField(),this.createStarField())}getConfig(){return{...this.config}}onResize(){this.uniforms&&(this.uniforms.uPixelRatio.value=this.renderer.getPixelRatio())}dispose(){this.disposed||(this.disposed=!0,this.removeStarField())}};var wf={type:"change"},uh={type:"start"},Ef={type:"end"},Rl=new Sn,Tf=new gi,$b=Math.cos(70*Be.DEG2RAD),Vt=new P,Ai=2*Math.PI,ht={NONE:-1,ROTATE:0,DOLLY:1,PAN:2,TOUCH_ROTATE:3,TOUCH_PAN:4,TOUCH_DOLLY_PAN:5,TOUCH_DOLLY_ROTATE:6},hh=1e-6,Cl=class extends to{constructor(e,i=null){super(e,i),this.state=ht.NONE,this.target=new P,this.cursor=new P,this.minDistance=0,this.maxDistance=1/0,this.minZoom=0,this.maxZoom=1/0,this.minTargetRadius=0,this.maxTargetRadius=1/0,this.minPolarAngle=0,this.maxPolarAngle=Math.PI,this.minAzimuthAngle=-1/0,this.maxAzimuthAngle=1/0,this.enableDamping=!1,this.dampingFactor=.05,this.enableZoom=!0,this.zoomSpeed=1,this.enableRotate=!0,this.rotateSpeed=1,this.keyRotateSpeed=1,this.enablePan=!0,this.panSpeed=1,this.screenSpacePanning=!0,this.keyPanSpeed=7,this.zoomToCursor=!1,this.autoRotate=!1,this.autoRotateSpeed=2,this.keys={LEFT:"ArrowLeft",UP:"ArrowUp",RIGHT:"ArrowRight",BOTTOM:"ArrowDown"},this.mouseButtons={LEFT:Jn.ROTATE,MIDDLE:Jn.DOLLY,RIGHT:Jn.PAN},this.touches={ONE:Qn.ROTATE,TWO:Qn.DOLLY_PAN},this.target0=this.target.clone(),this.position0=this.object.position.clone(),this.zoom0=this.object.zoom,this._cursorStyle="auto",this._domElementKeyEvents=null,this._lastPosition=new P,this._lastQuaternion=new vi,this._lastTargetPosition=new P,this._quat=new vi().setFromUnitVectors(e.up,new P(0,1,0)),this._quatInverse=this._quat.clone().invert(),this._spherical=new cr,this._sphericalDelta=new cr,this._scale=1,this._panOffset=new P,this._rotateStart=new oe,this._rotateEnd=new oe,this._rotateDelta=new oe,this._panStart=new oe,this._panEnd=new oe,this._panDelta=new oe,this._dollyStart=new oe,this._dollyEnd=new oe,this._dollyDelta=new oe,this._dollyDirection=new P,this._mouse=new oe,this._performCursorZoom=!1,this._pointers=[],this._pointerPositions={},this._controlActive=!1,this._onPointerMove=Qb.bind(this),this._onPointerDown=Jb.bind(this),this._onPointerUp=eS.bind(this),this._onContextMenu=aS.bind(this),this._onMouseWheel=nS.bind(this),this._onKeyDown=sS.bind(this),this._onTouchStart=rS.bind(this),this._onTouchMove=oS.bind(this),this._onMouseDown=tS.bind(this),this._onMouseMove=iS.bind(this),this._interceptControlDown=lS.bind(this),this._interceptControlUp=cS.bind(this),this.domElement!==null&&this.connect(this.domElement),this.update()}set cursorStyle(e){this._cursorStyle=e,e==="grab"?this.domElement.style.cursor="grab":this.domElement.style.cursor="auto"}get cursorStyle(){return this._cursorStyle}connect(e){super.connect(e),this.domElement.addEventListener("pointerdown",this._onPointerDown),this.domElement.addEventListener("pointercancel",this._onPointerUp),this.domElement.addEventListener("contextmenu",this._onContextMenu),this.domElement.addEventListener("wheel",this._onMouseWheel,{passive:!1}),this.domElement.ownerDocument.addEventListener("keydown",this._interceptControlDown,{passive:!0,capture:!0}),this.domElement.style.touchAction="none"}disconnect(){this.state=ht.NONE,this.domElement.removeEventListener("pointerdown",this._onPointerDown),this.domElement.ownerDocument.removeEventListener("pointermove",this._onPointerMove),this.domElement.ownerDocument.removeEventListener("pointerup",this._onPointerUp),this.domElement.removeEventListener("pointercancel",this._onPointerUp),this.domElement.removeEventListener("wheel",this._onMouseWheel),this.domElement.removeEventListener("contextmenu",this._onContextMenu),this.stopListenToKeyEvents(),this.domElement.ownerDocument.removeEventListener("keydown",this._interceptControlDown,{capture:!0}),this.domElement.ownerDocument.removeEventListener("keyup",this._interceptControlUp,{capture:!0}),this._controlActive=!1,this._pointers.length=0,this._pointerPositions={},this.domElement.style.touchAction="",this.domElement.style.cursor="auto"}dispose(){this.disconnect()}getPolarAngle(){return this._spherical.phi}getAzimuthalAngle(){return this._spherical.theta}getDistance(){return this.object.position.distanceTo(this.target)}listenToKeyEvents(e){e.addEventListener("keydown",this._onKeyDown),this._domElementKeyEvents=e}stopListenToKeyEvents(){this._domElementKeyEvents!==null&&(this._domElementKeyEvents.removeEventListener("keydown",this._onKeyDown),this._domElementKeyEvents=null)}saveState(){this.target0.copy(this.target),this.position0.copy(this.object.position),this.zoom0=this.object.zoom}reset(){this.target.copy(this.target0),this.object.position.copy(this.position0),this.object.zoom=this.zoom0,this.object.updateProjectionMatrix(),this.dispatchEvent(wf),this.update(),this.state=ht.NONE}pan(e,i){this._pan(e,i),this.update()}dollyIn(e){this._dollyIn(e),this.update()}dollyOut(e){this._dollyOut(e),this.update()}rotateLeft(e){this._rotateLeft(e),this.update()}rotateUp(e){this._rotateUp(e),this.update()}update(e=null){let i=this.object.position;Vt.copy(i).sub(this.target),Vt.applyQuaternion(this._quat),this._spherical.setFromVector3(Vt),this.autoRotate&&this.state===ht.NONE&&this._rotateLeft(this._getAutoRotationAngle(e)),this.enableDamping?(this._spherical.theta+=this._sphericalDelta.theta*this.dampingFactor,this._spherical.phi+=this._sphericalDelta.phi*this.dampingFactor):(this._spherical.theta+=this._sphericalDelta.theta,this._spherical.phi+=this._sphericalDelta.phi);let n=this.minAzimuthAngle,s=this.maxAzimuthAngle;isFinite(n)&&isFinite(s)&&(n<-Math.PI?n+=Ai:n>Math.PI&&(n-=Ai),s<-Math.PI?s+=Ai:s>Math.PI&&(s-=Ai),n<=s?this._spherical.theta=Math.max(n,Math.min(s,this._spherical.theta)):this._spherical.theta=this._spherical.theta>(n+s)/2?Math.max(n,this._spherical.theta):Math.min(s,this._spherical.theta)),this._spherical.phi=Math.max(this.minPolarAngle,Math.min(this.maxPolarAngle,this._spherical.phi)),this._spherical.makeSafe(),this.enableDamping===!0?this.target.addScaledVector(this._panOffset,this.dampingFactor):this.target.add(this._panOffset),this.target.sub(this.cursor),this.target.clampLength(this.minTargetRadius,this.maxTargetRadius),this.target.add(this.cursor);let r=!1;if(this.zoomToCursor&&this._performCursorZoom||this.object.isOrthographicCamera)this._spherical.radius=this._clampDistance(this._spherical.radius);else{let o=this._spherical.radius;this._spherical.radius=this._clampDistance(this._spherical.radius*this._scale),r=o!=this._spherical.radius}if(Vt.setFromSpherical(this._spherical),Vt.applyQuaternion(this._quatInverse),i.copy(this.target).add(Vt),this.object.lookAt(this.target),this.enableDamping===!0?(this._sphericalDelta.theta*=1-this.dampingFactor,this._sphericalDelta.phi*=1-this.dampingFactor,this._panOffset.multiplyScalar(1-this.dampingFactor)):(this._sphericalDelta.set(0,0,0),this._panOffset.set(0,0,0)),this.zoomToCursor&&this._performCursorZoom){let o=null;if(this.object.isPerspectiveCamera){let a=Vt.length();o=this._clampDistance(a*this._scale);let l=a-o;this.object.position.addScaledVector(this._dollyDirection,l),this.object.updateMatrixWorld(),r=!!l}else if(this.object.isOrthographicCamera){let a=new P(this._mouse.x,this._mouse.y,0);a.unproject(this.object);let l=this.object.zoom;this.object.zoom=Math.max(this.minZoom,Math.min(this.maxZoom,this.object.zoom/this._scale)),this.object.updateProjectionMatrix(),r=l!==this.object.zoom;let c=new P(this._mouse.x,this._mouse.y,0);c.unproject(this.object),this.object.position.sub(c).add(a),this.object.updateMatrixWorld(),o=Vt.length()}else console.warn("WARNING: OrbitControls.js encountered an unknown camera type - zoom to cursor disabled."),this.zoomToCursor=!1;o!==null&&(this.screenSpacePanning?this.target.set(0,0,-1).transformDirection(this.object.matrix).multiplyScalar(o).add(this.object.position):(Rl.origin.copy(this.object.position),Rl.direction.set(0,0,-1).transformDirection(this.object.matrix),Math.abs(this.object.up.dot(Rl.direction))<$b?this.object.lookAt(this.target):(Tf.setFromNormalAndCoplanarPoint(this.object.up,this.target),Rl.intersectPlane(Tf,this.target))))}else if(this.object.isOrthographicCamera){let o=this.object.zoom;this.object.zoom=Math.max(this.minZoom,Math.min(this.maxZoom,this.object.zoom/this._scale)),o!==this.object.zoom&&(this.object.updateProjectionMatrix(),r=!0)}return this._scale=1,this._performCursorZoom=!1,r||this._lastPosition.distanceToSquared(this.object.position)>hh||8*(1-this._lastQuaternion.dot(this.object.quaternion))>hh||this._lastTargetPosition.distanceToSquared(this.target)>hh?(this.dispatchEvent(wf),this._lastPosition.copy(this.object.position),this._lastQuaternion.copy(this.object.quaternion),this._lastTargetPosition.copy(this.target),!0):!1}_getAutoRotationAngle(e){return e!==null?Ai/60*this.autoRotateSpeed*e:Ai/60/60*this.autoRotateSpeed}_getZoomScale(e){let i=Math.abs(e*.01);return Math.pow(.95,this.zoomSpeed*i)}_rotateLeft(e){this._sphericalDelta.theta-=e}_rotateUp(e){this._sphericalDelta.phi-=e}_panLeft(e,i){Vt.setFromMatrixColumn(i,0),Vt.multiplyScalar(-e),this._panOffset.add(Vt)}_panUp(e,i){this.screenSpacePanning===!0?Vt.setFromMatrixColumn(i,1):(Vt.setFromMatrixColumn(i,0),Vt.crossVectors(this.object.up,Vt)),Vt.multiplyScalar(e),this._panOffset.add(Vt)}_pan(e,i){let n=this.domElement;if(this.object.isPerspectiveCamera){let s=this.object.position;Vt.copy(s).sub(this.target);let r=Vt.length();r*=Math.tan(this.object.fov/2*Math.PI/180),this._panLeft(2*e*r/n.clientHeight,this.object.matrix),this._panUp(2*i*r/n.clientHeight,this.object.matrix)}else this.object.isOrthographicCamera?(this._panLeft(e*(this.object.right-this.object.left)/this.object.zoom/n.clientWidth,this.object.matrix),this._panUp(i*(this.object.top-this.object.bottom)/this.object.zoom/n.clientHeight,this.object.matrix)):(console.warn("WARNING: OrbitControls.js encountered an unknown camera type - pan disabled."),this.enablePan=!1)}_dollyOut(e){this.object.isPerspectiveCamera||this.object.isOrthographicCamera?this._scale/=e:(console.warn("WARNING: OrbitControls.js encountered an unknown camera type - dolly/zoom disabled."),this.enableZoom=!1)}_dollyIn(e){this.object.isPerspectiveCamera||this.object.isOrthographicCamera?this._scale*=e:(console.warn("WARNING: OrbitControls.js encountered an unknown camera type - dolly/zoom disabled."),this.enableZoom=!1)}_updateZoomParameters(e,i){if(!this.zoomToCursor)return;this._performCursorZoom=!0;let n=this.domElement.getBoundingClientRect(),s=e-n.left,r=i-n.top,o=n.width,a=n.height;this._mouse.x=s/o*2-1,this._mouse.y=-(r/a)*2+1,this._dollyDirection.set(this._mouse.x,this._mouse.y,1).unproject(this.object).sub(this.object.position).normalize()}_clampDistance(e){return Math.max(this.minDistance,Math.min(this.maxDistance,e))}_handleMouseDownRotate(e){this._rotateStart.set(e.clientX,e.clientY)}_handleMouseDownDolly(e){this._updateZoomParameters(e.clientX,e.clientY),this._dollyStart.set(e.clientX,e.clientY)}_handleMouseDownPan(e){this._panStart.set(e.clientX,e.clientY)}_handleMouseMoveRotate(e){this._rotateEnd.set(e.clientX,e.clientY),this._rotateDelta.subVectors(this._rotateEnd,this._rotateStart).multiplyScalar(this.rotateSpeed);let i=this.domElement;this._rotateLeft(Ai*this._rotateDelta.x/i.clientHeight),this._rotateUp(Ai*this._rotateDelta.y/i.clientHeight),this._rotateStart.copy(this._rotateEnd),this.update()}_handleMouseMoveDolly(e){this._dollyEnd.set(e.clientX,e.clientY),this._dollyDelta.subVectors(this._dollyEnd,this._dollyStart),this._dollyDelta.y>0?this._dollyOut(this._getZoomScale(this._dollyDelta.y)):this._dollyDelta.y<0&&this._dollyIn(this._getZoomScale(this._dollyDelta.y)),this._dollyStart.copy(this._dollyEnd),this.zoomToCursor&&(this._performCursorZoom=!0,this._dollyDirection.set(this._mouse.x,this._mouse.y,1).unproject(this.object).sub(this.object.position).normalize()),this.update()}_handleMouseMovePan(e){this._panEnd.set(e.clientX,e.clientY),this._panDelta.subVectors(this._panEnd,this._panStart).multiplyScalar(this.panSpeed),this._pan(this._panDelta.x,this._panDelta.y),this._panStart.copy(this._panEnd),this.update()}_handleMouseWheel(e){this._updateZoomParameters(e.clientX,e.clientY),e.deltaY<0?this._dollyIn(this._getZoomScale(e.deltaY)):e.deltaY>0&&this._dollyOut(this._getZoomScale(e.deltaY)),this.update()}_handleKeyDown(e){let i=!1;switch(e.code){case this.keys.UP:e.ctrlKey||e.metaKey||e.shiftKey?this.enableRotate&&this._rotateUp(Ai*this.keyRotateSpeed/this.domElement.clientHeight):this.enablePan&&this._pan(0,this.keyPanSpeed),i=!0;break;case this.keys.BOTTOM:e.ctrlKey||e.metaKey||e.shiftKey?this.enableRotate&&this._rotateUp(-Ai*this.keyRotateSpeed/this.domElement.clientHeight):this.enablePan&&this._pan(0,-this.keyPanSpeed),i=!0;break;case this.keys.LEFT:e.ctrlKey||e.metaKey||e.shiftKey?this.enableRotate&&this._rotateLeft(Ai*this.keyRotateSpeed/this.domElement.clientHeight):this.enablePan&&this._pan(this.keyPanSpeed,0),i=!0;break;case this.keys.RIGHT:e.ctrlKey||e.metaKey||e.shiftKey?this.enableRotate&&this._rotateLeft(-Ai*this.keyRotateSpeed/this.domElement.clientHeight):this.enablePan&&this._pan(-this.keyPanSpeed,0),i=!0;break}i&&(e.preventDefault(),this.update())}_handleTouchStartRotate(e){if(this._pointers.length===1)this._rotateStart.set(e.pageX,e.pageY);else{let i=this._getSecondPointerPosition(e),n=.5*(e.pageX+i.x),s=.5*(e.pageY+i.y);this._rotateStart.set(n,s)}}_handleTouchStartPan(e){if(this._pointers.length===1)this._panStart.set(e.pageX,e.pageY);else{let i=this._getSecondPointerPosition(e),n=.5*(e.pageX+i.x),s=.5*(e.pageY+i.y);this._panStart.set(n,s)}}_handleTouchStartDolly(e){let i=this._getSecondPointerPosition(e),n=e.pageX-i.x,s=e.pageY-i.y,r=Math.sqrt(n*n+s*s);this._dollyStart.set(0,r)}_handleTouchStartDollyPan(e){this.enableZoom&&this._handleTouchStartDolly(e),this.enablePan&&this._handleTouchStartPan(e)}_handleTouchStartDollyRotate(e){this.enableZoom&&this._handleTouchStartDolly(e),this.enableRotate&&this._handleTouchStartRotate(e)}_handleTouchMoveRotate(e){if(this._pointers.length==1)this._rotateEnd.set(e.pageX,e.pageY);else{let n=this._getSecondPointerPosition(e),s=.5*(e.pageX+n.x),r=.5*(e.pageY+n.y);this._rotateEnd.set(s,r)}this._rotateDelta.subVectors(this._rotateEnd,this._rotateStart).multiplyScalar(this.rotateSpeed);let i=this.domElement;this._rotateLeft(Ai*this._rotateDelta.x/i.clientHeight),this._rotateUp(Ai*this._rotateDelta.y/i.clientHeight),this._rotateStart.copy(this._rotateEnd)}_handleTouchMovePan(e){if(this._pointers.length===1)this._panEnd.set(e.pageX,e.pageY);else{let i=this._getSecondPointerPosition(e),n=.5*(e.pageX+i.x),s=.5*(e.pageY+i.y);this._panEnd.set(n,s)}this._panDelta.subVectors(this._panEnd,this._panStart).multiplyScalar(this.panSpeed),this._pan(this._panDelta.x,this._panDelta.y),this._panStart.copy(this._panEnd)}_handleTouchMoveDolly(e){let i=this._getSecondPointerPosition(e),n=e.pageX-i.x,s=e.pageY-i.y,r=Math.sqrt(n*n+s*s);this._dollyEnd.set(0,r),this._dollyDelta.set(0,Math.pow(this._dollyEnd.y/this._dollyStart.y,this.zoomSpeed)),this._dollyOut(this._dollyDelta.y),this._dollyStart.copy(this._dollyEnd);let o=(e.pageX+i.x)*.5,a=(e.pageY+i.y)*.5;this._updateZoomParameters(o,a)}_handleTouchMoveDollyPan(e){this.enableZoom&&this._handleTouchMoveDolly(e),this.enablePan&&this._handleTouchMovePan(e)}_handleTouchMoveDollyRotate(e){this.enableZoom&&this._handleTouchMoveDolly(e),this.enableRotate&&this._handleTouchMoveRotate(e)}_addPointer(e){this._pointers.push(e.pointerId)}_removePointer(e){delete this._pointerPositions[e.pointerId];for(let i=0;i<this._pointers.length;i++)if(this._pointers[i]==e.pointerId){this._pointers.splice(i,1);return}}_isTrackingPointer(e){for(let i=0;i<this._pointers.length;i++)if(this._pointers[i]==e.pointerId)return!0;return!1}_trackPointer(e){let i=this._pointerPositions[e.pointerId];i===void 0&&(i=new oe,this._pointerPositions[e.pointerId]=i),i.set(e.pageX,e.pageY)}_getSecondPointerPosition(e){let i=e.pointerId===this._pointers[0]?this._pointers[1]:this._pointers[0];return this._pointerPositions[i]}_customWheelEvent(e){let i=e.deltaMode,n={clientX:e.clientX,clientY:e.clientY,deltaY:e.deltaY};switch(i){case 1:n.deltaY*=16;break;case 2:n.deltaY*=100;break}return e.ctrlKey&&!this._controlActive&&(n.deltaY*=10),n}};function Jb(t){this.enabled!==!1&&(this._pointers.length===0&&(this.domElement.setPointerCapture(t.pointerId),this.domElement.ownerDocument.addEventListener("pointermove",this._onPointerMove),this.domElement.ownerDocument.addEventListener("pointerup",this._onPointerUp)),!this._isTrackingPointer(t)&&(this._addPointer(t),t.pointerType==="touch"?this._onTouchStart(t):this._onMouseDown(t),this._cursorStyle==="grab"&&(this.domElement.style.cursor="grabbing")))}function Qb(t){this.enabled!==!1&&(t.pointerType==="touch"?this._onTouchMove(t):this._onMouseMove(t))}function eS(t){switch(this._removePointer(t),this._pointers.length){case 0:this.domElement.releasePointerCapture(t.pointerId),this.domElement.ownerDocument.removeEventListener("pointermove",this._onPointerMove),this.domElement.ownerDocument.removeEventListener("pointerup",this._onPointerUp),this.dispatchEvent(Ef),this.state=ht.NONE,this._cursorStyle==="grab"&&(this.domElement.style.cursor="grab");break;case 1:let e=this._pointers[0],i=this._pointerPositions[e];this._onTouchStart({pointerId:e,pageX:i.x,pageY:i.y});break}}function tS(t){let e;switch(t.button){case 0:e=this.mouseButtons.LEFT;break;case 1:e=this.mouseButtons.MIDDLE;break;case 2:e=this.mouseButtons.RIGHT;break;default:e=-1}switch(e){case Jn.DOLLY:if(this.enableZoom===!1)return;this._handleMouseDownDolly(t),this.state=ht.DOLLY;break;case Jn.ROTATE:if(t.ctrlKey||t.metaKey||t.shiftKey){if(this.enablePan===!1)return;this._handleMouseDownPan(t),this.state=ht.PAN}else{if(this.enableRotate===!1)return;this._handleMouseDownRotate(t),this.state=ht.ROTATE}break;case Jn.PAN:if(t.ctrlKey||t.metaKey||t.shiftKey){if(this.enableRotate===!1)return;this._handleMouseDownRotate(t),this.state=ht.ROTATE}else{if(this.enablePan===!1)return;this._handleMouseDownPan(t),this.state=ht.PAN}break;default:this.state=ht.NONE}this.state!==ht.NONE&&this.dispatchEvent(uh)}function iS(t){switch(this.state){case ht.ROTATE:if(this.enableRotate===!1)return;this._handleMouseMoveRotate(t);break;case ht.DOLLY:if(this.enableZoom===!1)return;this._handleMouseMoveDolly(t);break;case ht.PAN:if(this.enablePan===!1)return;this._handleMouseMovePan(t);break}}function nS(t){this.enabled===!1||this.enableZoom===!1||this.state!==ht.NONE||(t.preventDefault(),this.dispatchEvent(uh),this._handleMouseWheel(this._customWheelEvent(t)),this.dispatchEvent(Ef))}function sS(t){this.enabled!==!1&&this._handleKeyDown(t)}function rS(t){switch(this._trackPointer(t),this._pointers.length){case 1:switch(this.touches.ONE){case Qn.ROTATE:if(this.enableRotate===!1){this.state=ht.NONE;break}this._handleTouchStartRotate(t),this.state=ht.TOUCH_ROTATE;break;case Qn.PAN:if(this.enablePan===!1){this.state=ht.NONE;break}this._handleTouchStartPan(t),this.state=ht.TOUCH_PAN;break;default:this.state=ht.NONE}break;case 2:switch(this.touches.TWO){case Qn.DOLLY_PAN:if(this.enableZoom===!1&&this.enablePan===!1)return;this._handleTouchStartDollyPan(t),this.state=ht.TOUCH_DOLLY_PAN;break;case Qn.DOLLY_ROTATE:if(this.enableZoom===!1&&this.enableRotate===!1)return;this._handleTouchStartDollyRotate(t),this.state=ht.TOUCH_DOLLY_ROTATE;break;default:this.state=ht.NONE}break;default:this.state=ht.NONE}this.state!==ht.NONE&&this.dispatchEvent(uh)}function oS(t){switch(this._trackPointer(t),this.state){case ht.TOUCH_ROTATE:if(this.enableRotate===!1)return;this._handleTouchMoveRotate(t),this.update();break;case ht.TOUCH_PAN:if(this.enablePan===!1)return;this._handleTouchMovePan(t),this.update();break;case ht.TOUCH_DOLLY_PAN:if(this.enableZoom===!1&&this.enablePan===!1)return;this._handleTouchMoveDollyPan(t),this.update();break;case ht.TOUCH_DOLLY_ROTATE:if(this.enableZoom===!1&&this.enableRotate===!1)return;this._handleTouchMoveDollyRotate(t),this.update();break;default:this.state=ht.NONE}}function aS(t){this.enabled!==!1&&t.preventDefault()}function lS(t){t.key==="Control"&&(this._controlActive=!0,this.domElement.ownerDocument.addEventListener("keyup",this._interceptControlUp,{passive:!0,capture:!0}))}function cS(t){t.key==="Control"&&(this._controlActive=!1,this.domElement.ownerDocument.removeEventListener("keyup",this._interceptControlUp,{passive:!0,capture:!0}))}var Rf=class{renderer;camera;scene;lights;controls;starField;canvas;contextLost=!1;onContextLostCb=null;onContextRestoredCb=null;handleContextLost=t=>{t.preventDefault(),this.contextLost=!0,rt.warn("WebGL context lost"),this.onContextLostCb?.()};handleContextRestored=()=>{this.contextLost=!1,rt.info("WebGL context restored"),this.onContextRestoredCb?.()};constructor(t,e){this.canvas=t,this.renderer=fS(t,e),this.camera=pS(t,e),this.scene=new Hn,this.lights=mS(e),Af(this.scene,e),this.scene.add(this.lights.top),this.scene.add(this.lights.bottom),this.scene.add(this.lights.ambient),this.controls=e?.enableControls===!0?gS(this.camera,this.renderer):null,this.starField=new Mf(this.scene,this.renderer,e?.starField),this.canvas.addEventListener("webglcontextlost",this.handleContextLost),this.canvas.addEventListener("webglcontextrestored",this.handleContextRestored)}isContextLost(){return this.contextLost}onContextChange(t){this.onContextLostCb=t.onLost??null,this.onContextRestoredCb=t.onRestored??null}resize(t,e){let i=Math.max(1,t),n=Math.max(1,e);this.renderer.setSize(i,n),this.camera.aspect=i/n,this.camera.updateProjectionMatrix(),this.starField.onResize()}setBackground(t){Af(this.scene,{background:t})}setStarFieldEnabled(t){t?this.starField.enable():this.starField.disable()}setStarFieldConfig(t){t.count!==void 0&&this.starField.setCount(t.count),t.fieldRadius!==void 0&&this.starField.setFieldRadius(t.fieldRadius),t.twinkleSpeed!==void 0&&this.starField.setTwinkleSpeed(t.twinkleSpeed),t.rotationSpeed!==void 0&&this.starField.setRotationSpeed(t.rotationSpeed),t.minSize!==void 0&&this.starField.setMinSize(t.minSize),t.maxSize!==void 0&&this.starField.setMaxSize(t.maxSize)}update(t){this.starField.update(t),this.controls?.update()}dispose(){this.canvas.removeEventListener("webglcontextlost",this.handleContextLost),this.canvas.removeEventListener("webglcontextrestored",this.handleContextRestored),this.onContextLostCb=null,this.onContextRestoredCb=null,this.starField.dispose(),this.controls?.dispose(),this.controls=null,hS(this.scene),this.scene.clear(),this.renderer.dispose(),this.renderer.forceContextLoss()}};function hS(t){t.traverse(e=>{let i=e;i.geometry?.dispose();let n=i.material;if(n)for(let s of Array.isArray(n)?n:[n])uS(s)})}function uS(t){for(let e of Object.values(t))e instanceof Zt&&e.dispose();t.dispose()}function Cf(t){return{width:Math.max(1,t.clientWidth),height:Math.max(1,t.clientHeight)}}function dS(t){let e=typeof window>"u"?1:window.devicePixelRatio||1,i=t?.maxPixelRatio??2;return Math.min(e,i)}function fS(t,e){let i=t.getContext("webgl2",{antialias:!0,alpha:!0,stencil:!0,preserveDrawingBuffer:e?.preserveDrawingBuffer??!1}),n=new Tl({canvas:t,context:i,antialias:!0,alpha:!0,preserveDrawingBuffer:e?.preserveDrawingBuffer??!1});n.autoClearStencil=!0;let{width:s,height:r}=Cf(t);return n.setSize(s,r),n.setPixelRatio(dS(e)),e?.enableShadows===!0&&(n.shadowMap.enabled=!0,n.shadowMap.type=Ua),n}function pS(t,e){let i=e?.fov||100,n=e?.near||.1,s=e?.far||1e3,{width:r,height:o}=Cf(t),a=new ai(i,r/o,n,s),l=e?.cameraPosition||{x:0,y:0,z:6};return a.position.set(l.x,l.y,l.z),a.lookAt(0,0,0),a}function mS(t){let e=t?.lightIntensity||{},i=e.top??.7,n=e.bottom??.4,s=e.ambient??1,r=t?.enableShadows===!0,o=new or(16777215,i);o.position.set(0,500,2e3),r&&(o.castShadow=!0,o.shadow.mapSize.width=4048,o.shadow.mapSize.height=4048,o.shadow.camera.near=0,o.shadow.camera.far=1e3,o.shadow.camera.left=-200,o.shadow.camera.right=200,o.shadow.camera.top=200,o.shadow.camera.bottom=-200);let a=new or(16777215,n);return a.position.set(0,-500,400),r&&(a.castShadow=!0,a.shadow.mapSize.width=5048,a.shadow.mapSize.height=5048,a.shadow.camera.near=.5,a.shadow.camera.far=1e3,a.shadow.camera.left=-200,a.shadow.camera.right=200,a.shadow.camera.top=200,a.shadow.camera.bottom=-200),{top:o,bottom:a,ambient:new Qr(7963286,s)}}function gS(t,e){let i=new Cl(t,e.domElement);return i.enableDamping=!0,i.dampingFactor=.05,i.enableZoom=!1,i.target.set(0,0,0),i.update(),i}function Af(t,e){let i=e?.background;if(!i||i.type==="transparent"){t.background=null;return}if(i.type==="solid"&&i.color){t.background=new L(i.color);return}if(i.type==="gradient"&&i.gradient){t.background=vS(i.gradient.colors,i.gradient.direction||"vertical",i.gradient.opacity??i.opacity??1,i.gradient.angle,i.gradient.stops);return}}function vS(t,e,i=1,n,s){let r=document.createElement("canvas");r.width=512,r.height=512;let o=r.getContext("2d");o.globalAlpha=i;let a;return e==="radial"?a=o.createRadialGradient(256,256,0,256,256,512):typeof n=="number"&&Number.isFinite(n)?a=yS(o,n):e==="horizontal"?a=o.createLinearGradient(0,0,512,0):e==="diagonal"?a=o.createLinearGradient(0,0,512,512):a=o.createLinearGradient(0,0,0,512),xS(t.length,s).forEach((l,c)=>{a.addColorStop(Math.max(0,Math.min(1,l)),t[c])}),o.fillStyle=a,o.fillRect(0,0,512,512),new Mn(r)}function yS(t,e){let i=t.canvas,n=i.width,s=i.height,r=(e%360-90)*(Math.PI/180),o=Math.cos(r),a=Math.sin(r),l=n/2,c=s/2,h=l-o*l,d=c-a*c,u=l+o*l,f=c+a*c;return t.createLinearGradient(h,d,u,f)}function xS(t,e){if(t<=0)return[0];let i=_S(t,e);return i||(t===1?[0]:t===2?[0,1]:Array.from({length:t},(n,s)=>s/(t-1)))}function _S(t,e){if(!Array.isArray(e)||e.length!==t||t<=0)return;let i=e.map((n,s)=>{let r=Number(n);return Number.isFinite(r)?Math.max(0,Math.min(1,r)):t>1?s/(t-1):0});for(let n=1;n<i.length;n++)i[n]<i[n-1]&&(i[n]=i[n-1]);return i}function If(t,e=1e-4){e=Math.max(e,Number.EPSILON);let i={},n=t.getIndex(),s=t.getAttribute("position"),r=n?n.count:s.count,o=0,a=Object.keys(t.attributes),l=[],c=new Map,h=[],d=["getX","getY","getZ","getW"],u=e*.5,f=Math.log10(1/e),g=Math.pow(10,f),y=u*g;for(let p=0;p<r;p++){let x=n?n.getX(p):p,E="";for(let _=0,T=a.length;_<T;_++){let w=a[_],v=t.getAttribute(w),S=v.itemSize;for(let I=0;I<S;I++)E+=`${Math.trunc(v[d[I]](x)*g+y)},`}E in i?h.push(i[E]):(l.push(x),i[E]=o,h.push(o),o++)}let m=t.clone();for(let p in t.attributes)m.setAttribute(p,Pf(t.attributes[p],l,c));for(let p in t.morphAttributes)m.morphAttributes[p]=t.morphAttributes[p].map(x=>Pf(x,l,c));return m.setIndex(h),m}function Pf(t,e,i=new Map){let n=t.isInterleavedBufferAttribute,s=n?t.data:t,r=n?s.stride:t.itemSize,o=n?i.get(s):void 0;if(o===void 0){let l=new s.array.constructor(e.length*r);for(let c=0;c<e.length;c++)for(let h=0;h<r;h++)l[c*r+h]=s.array[e[c]*r+h];o=n?new s.constructor(l,r,s.meshPerAttribute):new t.constructor(l,t.itemSize,t.normalized,t.meshPerAttribute),o.setUsage(s.usage),n&&i.set(s,o)}let a=n?new t.constructor(o,t.itemSize,t.offset,t.normalized):o;return a.name=t.name,n||(a.gpuType=t.gpuType),a}function dh(t=180){let e=new Ui(1,t,t),i=If(e,1e-4);return e.dispose(),i}function Df(t,e,i,n,s){let{tX:r,tY:o,tZ:a,freqX:l,freqY:c,freqZ:h,ampX:d,ampY:u,ampZ:f,audioPush:g,audioFreqBoost:y,audioActive:m,responseSpeed:p,listeningBlend:x,thinkingBlend:E,thinkingProgress:_,touches:T,liquidVX:w,liquidVY:v,liquidStretch:S}=t,I=i.length,C=Math.floor(T.length/6),U=m?.3+p*.4:.25,k=E>.01,O=Math.sin(_*Math.PI*2)*1.5,R=Math.cos(_*Math.PI*2.5)*1.5,F=Math.sin(_*Math.PI*3)*1.5,X=Math.sin(_*Math.PI*5)*.3+.7,H=1-Math.pow(_,2),te=Math.sqrt(w*w+v*v),q=te>5e-4,J=q?w/te:0,ie=q?v/te:0,Me=Math.min(te*8,.8),Pe=g>.2,Z=Pe?Math.min(1,(g-.2)*1.5):0;for(let ae=0;ae<I;ae++){let ye=ae*3,xe=e[ye]??0,se=e[ye+1]??0,Te=e[ye+2]??0,ze=i[ae]??1,Le=Math.abs(xe)*d+Math.abs(se)*u+Math.abs(Te)*f,nt=s(xe*l*.5+r,se*c*.5+o,Te*h*.5+a)*.6+s(xe*l*.3+r*.7,se*c*.3+o*.7,Te*h*.3+a*.7)*.4,ut=s(xe*l*y+r*1.3,se*c*y+o*1.3,Te*h*y+a*1.3),Ye=Pe?s(xe*l*y*2+r*1.8,se*c*y*2+o*1.8,Te*h*y*2+a*1.8)*Z:0,Dt=.14*Le,Et=g*.25*Le,ii=g*.08*Le,_t=Dt*nt+Et*ut+ii*Ye,Bi=-Dt*nt*.7+Et*.4*ut,At=_t*(1-x)+Bi*x;if(k){let st=s(xe*2+r*3.5+O,se*2+o*3.5+R,Te*2+a*3.5+F),lt=s(xe*1+r*2.5-_*3,se*1+o*2.5+_*2.5,Te*1+a*2.5-_*3.5),pe=s(xe*.5+r*1.5,se*.5+o*1.5,Te*.5+a*1.5),bt=(st*.4+lt*.35+pe*.25)*X*.35*H*Le;At=At*(1-E)+bt*E}let di=1+At;if(C>0){let st=xe*ze,lt=se*ze,pe=Te*ze,bt=0;for(let De=0;De<C;De++){let ke=De*6,A=T[ke+4]??0;if(A<=.01)continue;let b=Math.hypot(st-(T[ke]??0),lt-(T[ke+1]??0),pe-(T[ke+2]??0)),B=2.1;if(b>B)continue;let ne=Math.max(0,1-b/B),ee=Math.pow(ne,3.2),ce=T[ke+3]??0,ue=T[ke+5]??0,K=-ce*.42*ee*A,$=Math.sin(b*2.4-ue*5.4)*.24*ee*A;bt+=K+$}bt!==0&&(di+=Math.max(-.7,Math.min(.5,bt)))}let Ft=ze+(Math.max(.55,Math.min(1.45,di))-ze)*U;i[ae]=Ft;let fi=xe*Ft,z=se*Ft,wi=Te*Ft;if(q){let st=(xe*J+se*ie)*Me*S,lt=st>0?st*.25:st*.15;fi+=J*lt*Ft,z+=ie*lt*Ft}n[ye]=fi,n[ye+1]=z,n[ye+2]=wi}}var Lf=Math.sqrt(3),Uf=Math.sqrt(5),LE=.5*(Lf-1),UE=(3-Lf)/6,bS=1/3,ln=1/6,NE=(Uf-1)/4,kE=(5-Uf)/20,fh=t=>Math.floor(t)|0;var ph=new Float64Array([1,1,0,-1,1,0,1,-1,0,-1,-1,0,1,0,1,-1,0,1,1,0,-1,-1,0,-1,0,1,1,0,-1,1,0,1,-1,0,-1,-1]);function Nf(t=Math.random){let e=SS(t),i=new Float64Array(e).map(r=>ph[r%12*3]),n=new Float64Array(e).map(r=>ph[r%12*3+1]),s=new Float64Array(e).map(r=>ph[r%12*3+2]);return function(o,a,l){let c,h,d,u,f=(o+a+l)*bS,g=fh(o+f),y=fh(a+f),m=fh(l+f),p=(g+y+m)*ln,x=g-p,E=y-p,_=m-p,T=o-x,w=a-E,v=l-_,S,I,C,U,k,O;T>=w?w>=v?(S=1,I=0,C=0,U=1,k=1,O=0):T>=v?(S=1,I=0,C=0,U=1,k=0,O=1):(S=0,I=0,C=1,U=1,k=0,O=1):w<v?(S=0,I=0,C=1,U=0,k=1,O=1):T<v?(S=0,I=1,C=0,U=0,k=1,O=1):(S=0,I=1,C=0,U=1,k=1,O=0);let R=T-S+ln,F=w-I+ln,X=v-C+ln,H=T-U+2*ln,te=w-k+2*ln,q=v-O+2*ln,J=T-1+3*ln,ie=w-1+3*ln,Me=v-1+3*ln,Pe=g&255,Z=y&255,ae=m&255,ye=.6-T*T-w*w-v*v;if(ye<0)c=0;else{let ze=Pe+e[Z+e[ae]];ye*=ye,c=ye*ye*(i[ze]*T+n[ze]*w+s[ze]*v)}let xe=.6-R*R-F*F-X*X;if(xe<0)h=0;else{let ze=Pe+S+e[Z+I+e[ae+C]];xe*=xe,h=xe*xe*(i[ze]*R+n[ze]*F+s[ze]*X)}let se=.6-H*H-te*te-q*q;if(se<0)d=0;else{let ze=Pe+U+e[Z+k+e[ae+O]];se*=se,d=se*se*(i[ze]*H+n[ze]*te+s[ze]*q)}let Te=.6-J*J-ie*ie-Me*Me;if(Te<0)u=0;else{let ze=Pe+1+e[Z+1+e[ae+1]];Te*=Te,u=Te*Te*(i[ze]*J+n[ze]*ie+s[ze]*Me)}return 32*(c+h+d+u)}}function SS(t){let i=new Uint8Array(512);for(let n=0;n<512/2;n++)i[n]=n;for(let n=0;n<512/2-1;n++){let s=n+~~(t()*(256-n)),r=i[n];i[n]=i[s],i[s]=r}for(let n=256;n<512;n++)i[n]=i[n-256];return i}var MS=Nf(),kf=new WeakMap,Ff=new WeakMap;function wS(t,e){let i=Ff.get(t);if(!i||i.length!==e.count*3){i=new Float32Array(e.count*3);for(let n=0;n<e.count;n++){let s=e.getX(n),r=e.getY(n),o=e.getZ(n),a=Math.hypot(s,r,o)||1;i[n*3]=s/a,i[n*3+1]=r/a,i[n*3+2]=o/a}Ff.set(t,i)}return i}var zf=new WeakMap;function TS(t){let e=zf.get(t);return e||(e={low:0,mid:0,high:0,level:0},zf.set(t,e)),e}function ES(t){let e=t.length,i=Math.floor(e*.1),n=Math.floor(e*.4),s=Math.floor(e*.7),r=0,o=0,a=0,l=0;for(let c=0;c<e;c++){let h=(t[c]??0)/255;c<i?r+=h:c<n?o+=h:c<s?a+=h:l+=h}return{low:r/i,mid:o/(n-i),high:a/(s-n),ultra:l/(e-s)}}var Of={bassSpike:.55,midSpike:.65,highSpike:.35,enabled:!0,reactivity:1.8,sensitivity:.08,breathing:.035,responseSpeed:.65,transientBoost:.4};function mh(t,e,i,n,s,r,o=1,a=1,l=1,c,h,d,u=1,f=[],g=0,y=0,m=0,p=Of,x){let E=performance.now()*3e-5,_=p.enabled;i.getByteFrequencyData(e);let T=_?ES(e):{low:0,mid:0,high:0,ultra:0},w=Math.min(1,Math.max(0,p.responseSpeed??.65)),v=Math.min(1,Math.max(0,p.transientBoost??.35)),S=p.reactivity??1.8,I=p.breathing??.035,C=TS(t),U=.12+w*.35;C.low+=(T.low-C.low)*U,C.mid+=(T.mid-C.mid)*U,C.high+=(T.high-C.high)*U;let k=T.low*.4+T.mid*.35+T.high*.2+T.ultra*.05;C.level+=(k-C.level)*U;let O=.15+v*.5,R={low:C.low*(1-O)+T.low*O,mid:C.mid*(1-O)+T.mid*O,high:C.high*(1-O)+T.high*O},F=C.level*(1-O)+k*O,X=p.sensitivity??.075,H=Math.max(.01,X)*.75,te=_&&F>H,q=_?R.low*p.bassSpike:0,J=_?R.mid*p.midSpike:0,ie=_?R.high*p.highSpike:0,Me=u*(1+(te?0:I*.15*Math.sin(E*60)));t.scale.set(Me,Me,Me);let Pe=_&&te?Math.min(3,(q*.7+J*.9+ie*.5)*S):0,Z=p.spikeDensity??1.5,ae=[];if(f.length>0){let ye=Date.now();for(let xe of f){let se=(ye-xe.startTime)/xe.duration,Te;if(se<.25){let ze=se/.25;Te=ze*ze}else{let ze=(se-.25)/.75;Te=1-Math.pow(ze,3)}Te<=.01||ae.push(xe.position.x,xe.position.y,xe.position.z,xe.strength,Te,se)}}return{frame:{tX:E*c,tY:E*h,tZ:E*d,freqX:Math.max(.025,n),freqY:Math.max(.025,s),freqZ:Math.max(.025,r),ampX:o,ampY:a,ampZ:l,audioPush:Pe,audioFreqBoost:1+Pe*Z,audioActive:te,responseSpeed:w,listeningBlend:g,thinkingBlend:y,thinkingProgress:m,touches:ae,liquidVX:x?.velocityX??0,liquidVY:x?.velocityY??0,liquidStretch:x?.stretch??0},audioActive:te}}function Bf(t,e,i,n,s,r,o=1,a=1,l=1,c,h,d,u=1,f=[],g=0,y=0,m=0,p=Of,x){let E=t.geometry.attributes.position;if(!E)return!1;let{frame:_,audioActive:T}=mh(t,e,i,n,s,r,o,a,l,c,h,d,u,f,g,y,m,p,x),w=kf.get(t);(!w||w.length!==E.count)&&(w=new Float32Array(E.count),w.fill(1),kf.set(t,w));let v=wS(t,E);return Df(_,v,w,E.array,MS),E.needsUpdate=!0,t.geometry.computeVertexNormals(),T}var Hf=class Vf{mesh;worker;geometry=null;generation=0;inFlight=!1;spare=null;static create(e,i){if(typeof Worker>"u")return null;try{return new Vf(e,i())}catch(n){return rt.warn("Blob displacement worker unavailable; displacing on the main thread.",n),null}}constructor(e,i){this.mesh=e,this.worker=i,i.addEventListener("message",this.onMessage),i.addEventListener("error",this.onError),i.addEventListener("messageerror",this.onError)}get active(){return this.worker!==null}submit(e){let i=this.worker;if(!i)return;let n=this.mesh.geometry,s=n.attributes.position;if(!s||n!==this.geometry&&!this.init(n)||this.inFlight)return;let r=s.count*3,o=this.spare;this.spare=null,(!o||o.positions.length!==r)&&(o={positions:new Float32Array(r),normals:new Float32Array(r)});let a={type:"frame",generation:this.generation,frame:e,positions:o.positions,normals:o.normals};this.inFlight=!0;try{i.postMessage(a,[o.positions.buffer,o.normals.buffer])}catch(l){this.fail(l)}}dispose(){this.worker?.terminate(),this.worker=null,this.geometry=null,this.spare=null}init(e){let i=this.worker,n=e.attributes.position;if(!i||!n)return!1;e.attributes.normal||e.computeVertexNormals(),this.geometry=e,this.generation++,this.spare=null;let s=Float32Array.from(n.array),r=e.index?.array,o=r?r instanceof Uint16Array?Uint16Array.from(r):Uint32Array.from(r):null,a={type:"init",generation:this.generation,positions:s,index:o},l=[s.buffer];o&&l.push(o.buffer);try{return i.postMessage(a,l),!0}catch(c){return this.fail(c),!1}}onMessage=e=>{let i=e.data;if(!i||i.type!=="frame")return;this.inFlight=!1;let n=this.geometry;if(!i.stale&&n&&i.generation===this.generation&&n===this.mesh.geometry){let s=n.attributes.position,r=n.attributes.normal;s&&s.array.length===i.positions.length&&(s.array.set(i.positions),s.needsUpdate=!0),r&&r.array.length===i.normals.length&&(r.array.set(i.normals),r.needsUpdate=!0)}this.spare={positions:i.positions,normals:i.normals}};onError=e=>{this.fail(e)};fail(e){this.worker&&(rt.warn("Blob displacement worker failed; displacing on the main thread.",e),this.worker.terminate(),this.worker=null,this.inFlight=!1)}};var Wf=`(function() {
	// node_modules/.pnpm/simplex-noise@4.0.3/node_modules/simplex-noise/dist/esm/simplex-noise.js
	const SQRT3 = /*#__PURE__*/ Math.sqrt(3);
	const SQRT5 = /*#__PURE__*/ Math.sqrt(5);
	.5 * (SQRT3 - 1);
	(3 - SQRT3) / 6;
	const F3 = 1 / 3;
	const G3 = 1 / 6;
	(SQRT5 - 1) / 4;
	(5 - SQRT5) / 20;
	const fastFloor = (x) => Math.floor(x) | 0;
	const grad3 = /*#__PURE__*/ new Float64Array([
		1,
		1,
		0,
		-1,
		1,
		0,
		1,
		-1,
		0,
		-1,
		-1,
		0,
		1,
		0,
		1,
		-1,
		0,
		1,
		1,
		0,
		-1,
		-1,
		0,
		-1,
		0,
		1,
		1,
		0,
		-1,
		1,
		0,
		1,
		-1,
		0,
		-1,
		-1
	]);
	/**
	* Creates a 3D noise function
	* @param random the random function that will be used to build the permutation table
	* @returns {NoiseFunction3D}
	*/
	function createNoise3D(random = Math.random) {
		const perm = buildPermutationTable(random);
		const permGrad3x = new Float64Array(perm).map((v) => grad3[v % 12 * 3]);
		const permGrad3y = new Float64Array(perm).map((v) => grad3[v % 12 * 3 + 1]);
		const permGrad3z = new Float64Array(perm).map((v) => grad3[v % 12 * 3 + 2]);
		return function noise3D(x, y, z) {
			let n0, n1, n2, n3;
			const s = (x + y + z) * F3;
			const i = fastFloor(x + s);
			const j = fastFloor(y + s);
			const k = fastFloor(z + s);
			const t = (i + j + k) * G3;
			const X0 = i - t;
			const Y0 = j - t;
			const Z0 = k - t;
			const x0 = x - X0;
			const y0 = y - Y0;
			const z0 = z - Z0;
			let i1, j1, k1;
			let i2, j2, k2;
			if (x0 >= y0) {
				if (y0 >= z0) {
					i1 = 1;
					j1 = 0;
					k1 = 0;
					i2 = 1;
					j2 = 1;
					k2 = 0;
				} else if (x0 >= z0) {
					i1 = 1;
					j1 = 0;
					k1 = 0;
					i2 = 1;
					j2 = 0;
					k2 = 1;
				} else {
					i1 = 0;
					j1 = 0;
					k1 = 1;
					i2 = 1;
					j2 = 0;
					k2 = 1;
				}
			} else if (y0 < z0) {
				i1 = 0;
				j1 = 0;
				k1 = 1;
				i2 = 0;
				j2 = 1;
				k2 = 1;
			} else if (x0 < z0) {
				i1 = 0;
				j1 = 1;
				k1 = 0;
				i2 = 0;
				j2 = 1;
				k2 = 1;
			} else {
				i1 = 0;
				j1 = 1;
				k1 = 0;
				i2 = 1;
				j2 = 1;
				k2 = 0;
			}
			const x1 = x0 - i1 + G3;
			const y1 = y0 - j1 + G3;
			const z1 = z0 - k1 + G3;
			const x2 = x0 - i2 + 2 * G3;
			const y2 = y0 - j2 + 2 * G3;
			const z2 = z0 - k2 + 2 * G3;
			const x3 = x0 - 1 + 3 * G3;
			const y3 = y0 - 1 + 3 * G3;
			const z3 = z0 - 1 + 3 * G3;
			const ii = i & 255;
			const jj = j & 255;
			const kk = k & 255;
			let t0 = .6 - x0 * x0 - y0 * y0 - z0 * z0;
			if (t0 < 0) n0 = 0;
			else {
				const gi0 = ii + perm[jj + perm[kk]];
				t0 *= t0;
				n0 = t0 * t0 * (permGrad3x[gi0] * x0 + permGrad3y[gi0] * y0 + permGrad3z[gi0] * z0);
			}
			let t1 = .6 - x1 * x1 - y1 * y1 - z1 * z1;
			if (t1 < 0) n1 = 0;
			else {
				const gi1 = ii + i1 + perm[jj + j1 + perm[kk + k1]];
				t1 *= t1;
				n1 = t1 * t1 * (permGrad3x[gi1] * x1 + permGrad3y[gi1] * y1 + permGrad3z[gi1] * z1);
			}
			let t2 = .6 - x2 * x2 - y2 * y2 - z2 * z2;
			if (t2 < 0) n2 = 0;
			else {
				const gi2 = ii + i2 + perm[jj + j2 + perm[kk + k2]];
				t2 *= t2;
				n2 = t2 * t2 * (permGrad3x[gi2] * x2 + permGrad3y[gi2] * y2 + permGrad3z[gi2] * z2);
			}
			let t3 = .6 - x3 * x3 - y3 * y3 - z3 * z3;
			if (t3 < 0) n3 = 0;
			else {
				const gi3 = ii + 1 + perm[jj + 1 + perm[kk + 1]];
				t3 *= t3;
				n3 = t3 * t3 * (permGrad3x[gi3] * x3 + permGrad3y[gi3] * y3 + permGrad3z[gi3] * z3);
			}
			return 32 * (n0 + n1 + n2 + n3);
		};
	}
	/**
	* Builds a random permutation table.
	* This is exported only for (internal) testing purposes.
	* Do not rely on this export.
	* @private
	*/
	function buildPermutationTable(random) {
		const tableSize = 512;
		const p = new Uint8Array(tableSize);
		for (let i = 0; i < tableSize / 2; i++) p[i] = i;
		for (let i = 0; i < tableSize / 2 - 1; i++) {
			const r = i + ~~(random() * (256 - i));
			const aux = p[i];
			p[i] = p[r];
			p[r] = aux;
		}
		for (let i = 256; i < tableSize; i++) p[i] = p[i - 256];
		return p;
	}
	/** Unit directions of an undisplaced sphere's vertices \u2014 the rest pose every frame starts from. */
	function restDirectionsFrom(positions) {
		const count = Math.floor(positions.length / 3);
		const rest = new Float32Array(count * 3);
		for (let i = 0; i < count; i++) {
			const x = positions[i * 3] ?? 0;
			const y = positions[i * 3 + 1] ?? 0;
			const z = positions[i * 3 + 2] ?? 0;
			const length = Math.hypot(x, y, z) || 1;
			rest[i * 3] = x / length;
			rest[i * 3 + 1] = y / length;
			rest[i * 3 + 2] = z / length;
		}
		return rest;
	}
	/**
	* Displace every vertex for one frame.
	*
	* \`previous\` holds each vertex's smoothed radius from the last frame (start it at 1) and is
	* updated in place; \`out\` receives the new positions, xyz-interleaved, and may be the
	* geometry's own position array.
	*/
	function displaceVertices(frame, rest, previous, out, noise3D) {
		const { tX, tY, tZ, freqX, freqY, freqZ, ampX, ampY, ampZ, audioPush, audioFreqBoost, audioActive, responseSpeed, listeningBlend, thinkingBlend, thinkingProgress, touches, liquidVX, liquidVY, liquidStretch } = frame;
		const count = previous.length;
		const touchCount = Math.floor(touches.length / 6);
		const smoothing = audioActive ? .3 + responseSpeed * .4 : .25;
		const thinking = thinkingBlend > .01;
		const thinkPhaseX = Math.sin(thinkingProgress * Math.PI * 2) * 1.5;
		const thinkPhaseY = Math.cos(thinkingProgress * Math.PI * 2.5) * 1.5;
		const thinkPhaseZ = Math.sin(thinkingProgress * Math.PI * 3) * 1.5;
		const thinkPulse = Math.sin(thinkingProgress * Math.PI * 5) * .3 + .7;
		const thinkFade = 1 - Math.pow(thinkingProgress, 2);
		const velocityMagnitude = Math.sqrt(liquidVX * liquidVX + liquidVY * liquidVY);
		const liquid = velocityMagnitude > 5e-4;
		const velDirX = liquid ? liquidVX / velocityMagnitude : 0;
		const velDirY = liquid ? liquidVY / velocityMagnitude : 0;
		const velocityInfluence = Math.min(velocityMagnitude * 8, .8);
		const detailOn = audioPush > .2;
		const detailWeight = detailOn ? Math.min(1, (audioPush - .2) * 1.5) : 0;
		for (let i = 0; i < count; i++) {
			const o = i * 3;
			const dx = rest[o] ?? 0;
			const dy = rest[o + 1] ?? 0;
			const dz = rest[o + 2] ?? 0;
			const prev = previous[i] ?? 1;
			const amplitudeMultiplier = Math.abs(dx) * ampX + Math.abs(dy) * ampY + Math.abs(dz) * ampZ;
			const idleNoise = noise3D(dx * freqX * .5 + tX, dy * freqY * .5 + tY, dz * freqZ * .5 + tZ) * .6 + noise3D(dx * freqX * .3 + tX * .7, dy * freqY * .3 + tY * .7, dz * freqZ * .3 + tZ * .7) * .4;
			const spikeNoise = noise3D(dx * freqX * audioFreqBoost + tX * 1.3, dy * freqY * audioFreqBoost + tY * 1.3, dz * freqZ * audioFreqBoost + tZ * 1.3);
			const detailNoise = detailOn ? noise3D(dx * freqX * audioFreqBoost * 2 + tX * 1.8, dy * freqY * audioFreqBoost * 2 + tY * 1.8, dz * freqZ * audioFreqBoost * 2 + tZ * 1.8) * detailWeight : 0;
			const idleAmp = .14 * amplitudeMultiplier;
			const audioAmp = audioPush * .25 * amplitudeMultiplier;
			const audioDetail = audioPush * .08 * amplitudeMultiplier;
			const speakingDisplacement = idleAmp * idleNoise + audioAmp * spikeNoise + audioDetail * detailNoise;
			const listeningDisplacement = -idleAmp * idleNoise * .7 + audioAmp * .4 * spikeNoise;
			let finalDisplacement = speakingDisplacement * (1 - listeningBlend) + listeningDisplacement * listeningBlend;
			if (thinking) {
				const thinkNoise1 = noise3D(dx * 2 + tX * 3.5 + thinkPhaseX, dy * 2 + tY * 3.5 + thinkPhaseY, dz * 2 + tZ * 3.5 + thinkPhaseZ);
				const thinkNoise2 = noise3D(dx * 1 + tX * 2.5 - thinkingProgress * 3, dy * 1 + tY * 2.5 + thinkingProgress * 2.5, dz * 1 + tZ * 2.5 - thinkingProgress * 3.5);
				const thinkNoise3 = noise3D(dx * .5 + tX * 1.5, dy * .5 + tY * 1.5, dz * .5 + tZ * 1.5);
				const thinkingDisplacement = (thinkNoise1 * .4 + thinkNoise2 * .35 + thinkNoise3 * .25) * thinkPulse * .35 * thinkFade * amplitudeMultiplier;
				finalDisplacement = finalDisplacement * (1 - thinkingBlend) + thinkingDisplacement * thinkingBlend;
			}
			let displacement = 1 + finalDisplacement;
			if (touchCount > 0) {
				const vx = dx * prev;
				const vy = dy * prev;
				const vz = dz * prev;
				let touchDisplacement = 0;
				for (let t = 0; t < touchCount; t++) {
					const b = t * 6;
					const ease = touches[b + 4] ?? 0;
					if (ease <= .01) continue;
					const dist = Math.hypot(vx - (touches[b] ?? 0), vy - (touches[b + 1] ?? 0), vz - (touches[b + 2] ?? 0));
					const influenceRadius = 2.1;
					if (dist > influenceRadius) continue;
					const influence = Math.max(0, 1 - dist / influenceRadius);
					const smoothInfluence = Math.pow(influence, 3.2);
					const strength = touches[b + 3] ?? 0;
					const progress = touches[b + 5] ?? 0;
					const sink = -strength * .42 * smoothInfluence * ease;
					const wave = Math.sin(dist * 2.4 - progress * 5.4) * .24 * smoothInfluence * ease;
					touchDisplacement += sink + wave;
				}
				if (touchDisplacement !== 0) displacement += Math.max(-.7, Math.min(.5, touchDisplacement));
			}
			const smoothed = prev + (Math.max(.55, Math.min(1.45, displacement)) - prev) * smoothing;
			previous[i] = smoothed;
			let px = dx * smoothed;
			let py = dy * smoothed;
			const pz = dz * smoothed;
			if (liquid) {
				const stretchAmount = (dx * velDirX + dy * velDirY) * velocityInfluence * liquidStretch;
				const deformation = stretchAmount > 0 ? stretchAmount * .25 : stretchAmount * .15;
				px += velDirX * deformation * smoothed;
				py += velDirY * deformation * smoothed;
			}
			out[o] = px;
			out[o + 1] = py;
			out[o + 2] = pz;
		}
	}
	/**
	* Smooth vertex normals for a triangle mesh \u2014 the same area-weighted accumulation as three's
	* \`BufferGeometry.computeVertexNormals()\`, so a worker-displaced blob shades exactly like one
	* displaced on the main thread.
	*/
	function computeVertexNormalsInto(positions, index, out) {
		out.fill(0);
		const face = (a, b, c, accumulate) => {
			const ax = positions[a * 3] ?? 0, ay = positions[a * 3 + 1] ?? 0, az = positions[a * 3 + 2] ?? 0;
			const bx = positions[b * 3] ?? 0, by = positions[b * 3 + 1] ?? 0, bz = positions[b * 3 + 2] ?? 0;
			const cx = positions[c * 3] ?? 0, cy = positions[c * 3 + 1] ?? 0, cz = positions[c * 3 + 2] ?? 0;
			const cbx = cx - bx, cby = cy - by, cbz = cz - bz;
			const abx = ax - bx, aby = ay - by, abz = az - bz;
			const nx = cby * abz - cbz * aby;
			const ny = cbz * abx - cbx * abz;
			const nz = cbx * aby - cby * abx;
			write(a, nx, ny, nz, accumulate);
			write(b, nx, ny, nz, accumulate);
			write(c, nx, ny, nz, accumulate);
		};
		const write = (v, nx, ny, nz, accumulate) => {
			const o = v * 3;
			if (accumulate) {
				out[o] = (out[o] ?? 0) + nx;
				out[o + 1] = (out[o + 1] ?? 0) + ny;
				out[o + 2] = (out[o + 2] ?? 0) + nz;
			} else {
				out[o] = nx;
				out[o + 1] = ny;
				out[o + 2] = nz;
			}
		};
		if (index) for (let i = 0; i + 2 < index.length; i += 3) face(index[i] ?? 0, index[i + 1] ?? 0, index[i + 2] ?? 0, true);
		else {
			const count = Math.floor(positions.length / 3);
			for (let i = 0; i + 2 < count; i += 3) face(i, i + 1, i + 2, false);
		}
		const count = Math.floor(out.length / 3);
		for (let i = 0; i < count; i++) {
			const x = out[i * 3] ?? 0, y = out[i * 3 + 1] ?? 0, z = out[i * 3 + 2] ?? 0;
			const length = Math.hypot(x, y, z) || 1;
			out[i * 3] = x / length;
			out[i * 3 + 1] = y / length;
			out[i * 3 + 2] = z / length;
		}
	}
	// src/avatar/renderers/blob-xyz/displacementProtocol.ts
	/**
	* The message protocol between BlobXyz and its displacement worker, as a plain function so
	* it can be unit-tested without a real Worker (the worker entry only wires it to \`self\`).
	*
	*   main \u2192 worker  \`init\`   a fresh geometry: its rest positions and triangle index
	*   main \u2192 worker  \`frame\`  one frame's numbers, plus two buffers to write into (transferred)
	*   worker \u2192 main  \`frame\`  the same two buffers back, filled with positions and normals
	*
	* Every message carries a \`generation\`, bumped on each \`init\`. A mesh-detail change rebuilds
	* the geometry while a frame for the old one may still be in flight; its reply comes back
	* marked stale and its buffers are simply recycled, never written into the new geometry.
	*
	* The per-vertex smoothing state lives HERE, on the worker side \u2014 it is what makes the
	* surface ease from frame to frame instead of jumping, and it is per vertex, so it stays
	* with the code that walks the vertices.
	*/
	/** Returns the worker's message handler; a reply is \`{ message, transfer }\` or null. */
	function createDisplacementHandler(noise3D) {
		let state = null;
		return (msg) => {
			if (msg.type === "init") {
				const rest = restDirectionsFrom(msg.positions);
				const previous = new Float32Array(rest.length / 3);
				previous.fill(1);
				state = {
					generation: msg.generation,
					rest,
					previous,
					index: msg.index
				};
				return null;
			}
			const { positions, normals } = msg;
			const transfer = [positions.buffer, normals.buffer];
			const current = state;
			if (!current || msg.generation !== current.generation || positions.length !== current.rest.length) return {
				message: {
					type: "frame",
					generation: msg.generation,
					stale: true,
					positions,
					normals
				},
				transfer
			};
			displaceVertices(msg.frame, current.rest, current.previous, positions, noise3D);
			computeVertexNormalsInto(positions, current.index, normals);
			return {
				message: {
					type: "frame",
					generation: msg.generation,
					stale: false,
					positions,
					normals
				},
				transfer
			};
		};
	}
	// src/avatar/renderers/blob-xyz/displacement.worker.ts
	/**
	* The blob's displacement worker. Imported by \`displacementWorker.ts\` with Vite's
	* \`?worker&inline\`, so the library build bundles this file \u2014 and simplex-noise with it \u2014
	* into one self-contained script carried inside the package: consumers need no worker
	* support from their own bundler, and nothing here resolves a bare import at runtime.
	*/
	const handle = createDisplacementHandler(createNoise3D());
	const scope = self;
	scope.onmessage = (event) => {
		const reply = handle(event.data);
		if (reply) scope.postMessage(reply.message, reply.transfer);
	};
})();
`,Gf=typeof self<"u"&&self.Blob&&new Blob(["(self.URL || self.webkitURL).revokeObjectURL(self.location.href);",Wf],{type:"text/javascript;charset=utf-8"});function Xf(t){let e;try{if(e=Gf&&(self.URL||self.webkitURL).createObjectURL(Gf),!e)throw"";let i=new Worker(e,{name:t?.name});return i.addEventListener("error",()=>{(self.URL||self.webkitURL).revokeObjectURL(e)}),i}catch{return new Worker("data:text/javascript;charset=utf-8,"+encodeURIComponent(Wf),{name:t?.name})}}function qf(){return new Xf({name:"kwami-blob-displacement"})}var Yf=`varying vec3 vNormal;
varying vec3 vPosition;
varying vec2 vUv;

void main(){
  vNormal=normalize(normalMatrix*normal);
  vPosition=position;
  vUv=uv;
  gl_Position=projectionMatrix*modelViewMatrix*vec4(position,1.);
}
`;var Zf=`varying vec3 vNormal;
varying vec3 vPosition;
varying vec2 vUv;
uniform vec3 _color1;
uniform vec3 _color2;
uniform vec3 _color3;
uniform vec3 lightPosition;
uniform vec3 specular_color;
uniform float shininess;
uniform float opacity;
uniform sampler2D backgroundTexture;
uniform bool useBackgroundTexture;
uniform float lightIntensity;

void main(){
  vec3 lightDir=normalize(lightPosition-vPosition);
  vec3 viewDir=normalize(-vPosition);
  vec3 reflectDir=reflect(-lightDir,vNormal);
  // Only calculate specular if shininess > 0
  float spec = 0.0;
  if(shininess > 0.0) {
    // Scale shininess to be more intuitive (0-200 range)
    // Lower values = less shine, higher values = more shine
    float adjustedShininess = max(1.0, shininess);
    float specIntensity = shininess / 200.0; // Normalize intensity
    spec = pow(max(dot(viewDir,reflectDir),0.),adjustedShininess) * specIntensity;
  }
  vec3 specular=specular_color*spec;
  float angle=atan(vPosition.y,vPosition.x);
  vec3 weights=.5+.5*vec3(cos(angle),cos(angle-2.09439510239),cos(angle-4.18879020479));
  float total=weights.x+weights.y+weights.z+0.0001;
  weights/=total;
  vec3 _color=_color1*weights.x+_color2*weights.y+_color3*weights.z;
  vec3 finalColor=clamp(_color+specular,0.,1.);

  if(lightIntensity>0.){
    float normalizedIntensity=clamp(lightIntensity/2.5,0.,3.);
    float rim=pow(1.-max(dot(normalize(vNormal),viewDir),0.),2.);
    vec3 emissionColor=finalColor*(0.4+rim*0.6);
    finalColor=clamp(finalColor+emissionColor*normalizedIntensity,0.,1.);
  }
  float alpha = opacity;

  if (useBackgroundTexture) {
    // When a blob surface texture is provided, use it as the primary color
    // (independent from material alpha used for transparency)
    vec3 backgroundColor = texture2D(backgroundTexture, vUv).rgb;
    finalColor = backgroundColor;
  }

  gl_FragColor=vec4(finalColor,alpha);
}
`;function gh(t){let e=t.opacity<.999;return new ve({vertexShader:Yf,fragmentShader:Zf,wireframe:t.wireframe,lights:!1,transparent:e,depthWrite:!e,uniforms:{lightPosition:{value:new P(t.lightPosition.x,t.lightPosition.y,t.lightPosition.z)},shininess:{value:t.shininess},specular_color:{value:new L(16777215)},_color1:{value:new L(t.color1)},_color2:{value:new L(t.color2)},_color3:{value:new L(t.color3)},opacity:{value:t.opacity},backgroundTexture:{value:null},useBackgroundTexture:{value:!1},lightIntensity:{value:0}}})}var jf=`varying vec3 vNormal;
varying vec3 vPosition;
varying vec2 vUv;

void main(){
  vNormal=normalize(normalMatrix*normal);
  vPosition=position;
  vUv=uv;
  gl_Position=projectionMatrix*modelViewMatrix*vec4(position,1.);
}
`;var Kf=`varying vec3 vNormal;
varying vec3 vPosition;
varying vec2 vUv;
uniform vec3 _color1;
uniform vec3 _color2;
uniform vec3 _color3;
uniform vec3 lightPosition;
uniform vec3 specular_color;
uniform float shininess;
uniform float opacity;
uniform sampler2D backgroundTexture;
uniform bool useBackgroundTexture;
uniform float lightIntensity;

void main(){
  vec3 lightDir=normalize(lightPosition-vPosition);
  vec3 viewDir=normalize(-vPosition);
  vec3 reflectDir=reflect(-lightDir,vNormal);
  // Only calculate specular if shininess > 0
  float spec = 0.0;
  if(shininess > 0.0) {
    // Scale shininess to be more intuitive (0-200 range)
    // Lower values = less shine, higher values = more shine
    float adjustedShininess = max(1.0, shininess);
    float specIntensity = shininess / 200.0; // Normalize intensity
    spec = pow(max(dot(viewDir,reflectDir),0.),adjustedShininess) * specIntensity;
  }
  vec3 specular=specular_color*spec;
  
  // Normalize Y position to range [0, 1] based on blob radius
  // Assuming the blob is roughly spherical with radius ~1
  float normalizedY = (vPosition.y + 1.0) / 2.0; // Maps from [-1, 1] to [0, 1]
  
  vec3 _color;
  
  // Create three bands: top (color1), middle (color2), bottom (color3)
  // Top band: normalizedY > 0.66
  // Middle band (donut): 0.33 < normalizedY < 0.66
  // Bottom band: normalizedY < 0.33
  
  if (normalizedY > 0.66) {
    // Top zone: transition from color2 to color1
    float t = (normalizedY - 0.66) / 0.34; // Normalize to [0, 1]
    _color = mix(_color2, _color1, smoothstep(0.0, 1.0, t));
  } else if (normalizedY > 0.33) {
    // Middle zone (donut): pure color2 with slight gradients at edges
    float distFromCenter = abs(normalizedY - 0.5) / 0.17; // Distance from center of middle band
    _color = _color2;
  } else {
    // Bottom zone: transition from color2 to color3
    float t = normalizedY / 0.33; // Normalize to [0, 1]
    _color = mix(_color3, _color2, smoothstep(0.0, 1.0, t));
  }
  
  vec3 finalColor=clamp(_color+specular,0.,1.);

  if(lightIntensity>0.){
    float normalizedIntensity=clamp(lightIntensity/2.5,0.,3.);
    float rim=pow(1.-max(dot(normalize(vNormal),viewDir),0.),2.);
    vec3 emissionColor=finalColor*(0.4+rim*0.6);
    finalColor=clamp(finalColor+emissionColor*normalizedIntensity,0.,1.);
  }
  float alpha = opacity;

  if (useBackgroundTexture) {
    vec3 backgroundColor = texture2D(backgroundTexture, vUv).rgb;
    finalColor = backgroundColor;
  }

  gl_FragColor=vec4(finalColor,alpha);
}
`;function $f(t){let e=t.opacity<.999;return new ve({vertexShader:jf,fragmentShader:Kf,wireframe:t.wireframe,lights:!1,transparent:e,depthWrite:!e,uniforms:{lightPosition:{value:new P(t.lightPosition.x,t.lightPosition.y,t.lightPosition.z)},shininess:{value:t.shininess},specular_color:{value:new L(16777215)},_color1:{value:new L(t.color1)},_color2:{value:new L(t.color2)},_color3:{value:new L(t.color3)},opacity:{value:t.opacity},backgroundTexture:{value:null},useBackgroundTexture:{value:!1},lightIntensity:{value:0}}})}var Jf=`varying vec3 vNormal;
varying vec3 vPosition;
varying vec2 vUv;

void main(){
  vNormal=normalize(normalMatrix*normal);
  vPosition=(modelViewMatrix*vec4(position,1.)).xyz;
  vUv=uv;
  gl_Position=projectionMatrix*modelViewMatrix*vec4(position,1.);
}
`;var Qf=`varying vec3 vNormal;
varying vec3 vPosition;
varying vec2 vUv;
uniform vec3 _color1;
uniform vec3 _color2;
uniform vec3 _color3;
uniform vec3 lightPosition;
uniform vec3 specular_color;
uniform float shininess;
uniform float opacity;
uniform sampler2D backgroundTexture;
uniform bool useBackgroundTexture;
uniform float lightIntensity;

float vintageStripes(float x,float frequency,float width){
  return smoothstep(.5-width*.5,.5+width*.5,mod(x*frequency+.5,1.));
}

void main(){
  vec3 lightDir=normalize(lightPosition-vPosition);
  vec3 viewDir=normalize(-vPosition);
  vec3 reflectDir=reflect(-lightDir,vNormal);
  // Only calculate specular if shininess > 0
  float spec = 0.0;
  if(shininess > 0.0) {
    // Scale shininess to be more intuitive (0-200 range)
    // Lower values = less shine, higher values = more shine
    float adjustedShininess = max(1.0, shininess);
    float specIntensity = shininess / 200.0; // Normalize intensity
    spec = pow(max(dot(viewDir,reflectDir),0.),adjustedShininess) * specIntensity;
  }
  vec3 specular=specular_color*spec;
  
  // Create vintage stripes using the Tricolor colors
  float stripeX=vintageStripes(vPosition.x,5.,.1);
  float stripeY=vintageStripes(vPosition.y,5.,.1);
  float stripeZ=vintageStripes(vPosition.z,5.,.1);
  
  // Mix colors based on stripes
  vec3 color=mix(_color1,_color2,stripeX);
  color=mix(color,_color3,stripeY*0.5);
  
  vec3 finalColor=clamp(color+specular,0.,1.);

  if(lightIntensity>0.){
    float normalizedIntensity=clamp(lightIntensity/2.5,0.,3.);
    float rim=pow(1.-max(dot(normalize(vNormal),viewDir),0.),2.);
    vec3 emissionColor=finalColor*(0.4+rim*0.6);
    finalColor=clamp(finalColor+emissionColor*normalizedIntensity,0.,1.);
  }
  float alpha = opacity;

  if (useBackgroundTexture) {
    vec3 backgroundColor = texture2D(backgroundTexture, vUv).rgb;
    finalColor = backgroundColor;
  }

  gl_FragColor=vec4(finalColor,alpha);
}
`;function ep(t){let e=t.opacity,i=e<.999;return new ve({vertexShader:Jf,fragmentShader:Qf,wireframe:t.wireframe,lights:!1,transparent:i,depthWrite:!i,uniforms:{lightPosition:{value:new P(t.lightPosition.x,t.lightPosition.y,t.lightPosition.z)},shininess:{value:t.shininess},specular_color:{value:new L(16777215)},_color1:{value:new L(t.color1)},_color2:{value:new L(t.color2)},_color3:{value:new L(t.color3)},opacity:{value:e},backgroundTexture:{value:null},useBackgroundTexture:{value:!1},lightIntensity:{value:0}}})}var tp=`varying vec3 vNormal;
varying vec3 vPosition;
varying vec2 vUv;

void main(){
  vNormal=normalize(normalMatrix*normal);
  vPosition=position;
  vUv=uv;
  gl_Position=projectionMatrix*modelViewMatrix*vec4(position,1.);
}
`;var ip=`varying vec3 vNormal;
varying vec3 vPosition;
varying vec2 vUv;
uniform vec3 _color1;
uniform vec3 _color2;
uniform vec3 _color3;
uniform vec3 lightPosition;
uniform vec3 specular_color;
uniform float shininess;
uniform float opacity;
uniform sampler2D backgroundTexture;
uniform bool useBackgroundTexture;
uniform float lightIntensity;

vec3 mod289(vec3 x){return x-floor(x*(1./289.))*289.;}
vec4 mod289(vec4 x){return x-floor(x*(1./289.))*289.;}
vec4 permute(vec4 x){return mod289(((x*34.)+1.)*x);}
vec4 taylorInvSqrt(vec4 r){return 1.79284291400159-.85373472095314*r;}

float snoise(vec3 v){
  const vec2 C=vec2(1./6.,1./3.);
  const vec4 D=vec4(0.,.5,1.,2.);
  vec3 i=floor(v+dot(v,C.yyy));
  vec3 x0=v-i+dot(i,C.xxx);
  vec3 g=step(x0.yzx,x0.xyz);
  vec3 l=1.-g;
  vec3 i1=min(g.xyz,l.zxy);
  vec3 i2=max(g.xyz,l.zxy);
  vec3 x1=x0-i1+C.xxx;
  vec3 x2=x0-i2+C.yyy;
  vec3 x3=x0-D.yyy;
  i=mod289(i);
  vec4 p=permute(permute(permute(
    i.z+vec4(0.,i1.z,i2.z,1.))
    +i.y+vec4(0.,i1.y,i2.y,1.))
    +i.x+vec4(0.,i1.x,i2.x,1.));
  float n_=.142857142857;
  vec3 ns=n_*D.wyz-D.xzx;
  vec4 j=p-49.*floor(p*ns.z*ns.z);
  vec4 x_=floor(j*ns.z);
  vec4 y_=floor(j-7.*x_);
  vec4 x=x_*ns.x+ns.yyyy;
  vec4 y=y_*ns.x+ns.yyyy;
  vec4 h=1.-abs(x)-abs(y);
  vec4 b0=vec4(x.xy,y.xy);
  vec4 b1=vec4(x.zw,y.zw);
  vec4 s0=floor(b0)*2.+1.;
  vec4 s1=floor(b1)*2.+1.;
  vec4 sh=-step(h,vec4(0.));
  vec4 a0=b0.xzyw+s0.xzyw*sh.xxyy;
  vec4 a1=b1.xzyw+s1.xzyw*sh.zzww;
  vec3 p0=vec3(a0.xy,h.x);
  vec3 p1=vec3(a0.zw,h.y);
  vec3 p2=vec3(a1.xy,h.z);
  vec3 p3=vec3(a1.zw,h.w);
  vec4 norm=taylorInvSqrt(vec4(dot(p0,p0),dot(p1,p1),dot(p2,p2),dot(p3,p3)));
  p0*=norm.x;p1*=norm.y;p2*=norm.z;p3*=norm.w;
  vec4 m=max(.6-vec4(dot(x0,x0),dot(x1,x1),dot(x2,x2),dot(x3,x3)),0.);
  m=m*m;
  return 42.*dot(m*m,vec4(dot(p0,x0),dot(p1,x1),dot(p2,x2),dot(p3,x3)));
}

void main(){
  vec3 lightDir=normalize(lightPosition-vPosition);
  vec3 viewDir=normalize(-vPosition);
  vec3 reflectDir=reflect(-lightDir,vNormal);
  float spec=0.;
  if(shininess>0.){
    float adjustedShininess=max(1.,shininess);
    float specIntensity=shininess/200.;
    spec=pow(max(dot(viewDir,reflectDir),0.),adjustedShininess)*specIntensity;
  }
  vec3 specular=specular_color*spec;

  float n1=snoise(vPosition*1.8)*.5+.5;
  float n2=snoise(vPosition*3.2+vec3(5.2,1.3,2.8))*.5+.5;
  float n3=snoise(vPosition*0.9+vec3(9.1,4.7,6.3))*.5+.5;

  float w1=smoothstep(.2,.8,n1);
  float w2=smoothstep(.3,.7,n2);
  float w3=smoothstep(.25,.75,n3);
  float total=w1+w2+w3+.001;
  w1/=total;w2/=total;w3/=total;

  vec3 _color=_color1*w1+_color2*w2+_color3*w3;

  vec3 finalColor=clamp(_color+specular,0.,1.);

  if(lightIntensity>0.){
    float normalizedIntensity=clamp(lightIntensity/2.5,0.,3.);
    float rim=pow(1.-max(dot(normalize(vNormal),viewDir),0.),2.);
    vec3 emissionColor=finalColor*(.4+rim*.6);
    finalColor=clamp(finalColor+emissionColor*normalizedIntensity,0.,1.);
  }
  float alpha=opacity;

  if(useBackgroundTexture){
    vec3 backgroundColor=texture2D(backgroundTexture,vUv).rgb;
    finalColor=backgroundColor;
  }

  gl_FragColor=vec4(finalColor,alpha);
}
`;function np(t){let e=t.opacity<.999;return new ve({vertexShader:tp,fragmentShader:ip,wireframe:t.wireframe,lights:!1,transparent:e,depthWrite:!e,uniforms:{lightPosition:{value:new P(t.lightPosition.x,t.lightPosition.y,t.lightPosition.z)},shininess:{value:t.shininess},specular_color:{value:new L(16777215)},_color1:{value:new L(t.color1)},_color2:{value:new L(t.color2)},_color3:{value:new L(t.color3)},opacity:{value:t.opacity},backgroundTexture:{value:null},useBackgroundTexture:{value:!1},lightIntensity:{value:0}}})}var sp=`varying vec3 vNormal;
varying vec3 vPosition;
varying vec2 vUv;
varying vec3 vWorldNormal;
varying vec3 vViewDir;

void main(){
  vNormal=normalize(normalMatrix*normal);
  vPosition=position;
  vUv=uv;
  vec4 worldPos=modelViewMatrix*vec4(position,1.);
  vWorldNormal=normalize(normalMatrix*normal);
  vViewDir=normalize(-worldPos.xyz);
  gl_Position=projectionMatrix*worldPos;
}
`;var rp=`varying vec3 vNormal;
varying vec3 vPosition;
varying vec2 vUv;
varying vec3 vWorldNormal;
varying vec3 vViewDir;
uniform vec3 _color1;
uniform vec3 _color2;
uniform vec3 _color3;
uniform vec3 lightPosition;
uniform vec3 specular_color;
uniform float shininess;
uniform float opacity;
uniform sampler2D backgroundTexture;
uniform bool useBackgroundTexture;
uniform float lightIntensity;

void main(){
  vec3 lightDir=normalize(lightPosition-vPosition);
  vec3 viewDir=normalize(vViewDir);
  vec3 norm=normalize(vWorldNormal);
  vec3 reflectDir=reflect(-lightDir,norm);

  float fresnel=1.-max(dot(norm,viewDir),0.);
  float fresnelPow=pow(fresnel,2.5);

  vec3 coreColor=_color1*.6+_color2*.4;
  vec3 rimColor=_color2*.4+_color3*.6;
  vec3 glowColor=_color3*.5+_color1*.5;

  vec3 _color=mix(coreColor,rimColor,fresnelPow);
  _color+=glowColor*pow(fresnel,4.)*.5;

  float spec=0.;
  if(shininess>0.){
    float adjustedShininess=max(1.,shininess);
    float specIntensity=shininess/200.;
    spec=pow(max(dot(viewDir,reflectDir),0.),adjustedShininess)*specIntensity;
  }
  vec3 specular=specular_color*spec;

  vec3 finalColor=clamp(_color+specular,0.,1.);

  if(lightIntensity>0.){
    float normalizedIntensity=clamp(lightIntensity/2.5,0.,3.);
    float rim=pow(fresnel,2.);
    vec3 emissionColor=finalColor*(.4+rim*.6);
    finalColor=clamp(finalColor+emissionColor*normalizedIntensity,0.,1.);
  }

  float alpha=mix(opacity*.35,opacity,fresnelPow);

  if(useBackgroundTexture){
    vec3 backgroundColor=texture2D(backgroundTexture,vUv).rgb;
    finalColor=backgroundColor;
  }

  gl_FragColor=vec4(finalColor,alpha);
}
`;function op(t){return new ve({vertexShader:sp,fragmentShader:rp,wireframe:t.wireframe,lights:!1,transparent:!0,depthWrite:!1,uniforms:{lightPosition:{value:new P(t.lightPosition.x,t.lightPosition.y,t.lightPosition.z)},shininess:{value:t.shininess},specular_color:{value:new L(16777215)},_color1:{value:new L(t.color1)},_color2:{value:new L(t.color2)},_color3:{value:new L(t.color3)},opacity:{value:t.opacity},backgroundTexture:{value:null},useBackgroundTexture:{value:!1},lightIntensity:{value:0}}})}var ap=`varying vec3 vNormal;
varying vec3 vPosition;
varying vec2 vUv;
varying vec3 vWorldNormal;
varying vec3 vViewDir;

void main(){
  vNormal=normalize(normalMatrix*normal);
  vPosition=position;
  vUv=uv;
  vec4 worldPos=modelViewMatrix*vec4(position,1.);
  vWorldNormal=normalize(normalMatrix*normal);
  vViewDir=normalize(-worldPos.xyz);
  gl_Position=projectionMatrix*worldPos;
}
`;var lp=`varying vec3 vNormal;
varying vec3 vPosition;
varying vec2 vUv;
varying vec3 vWorldNormal;
varying vec3 vViewDir;
uniform vec3 _color1;
uniform vec3 _color2;
uniform vec3 _color3;
uniform vec3 lightPosition;
uniform vec3 specular_color;
uniform float shininess;
uniform float opacity;
uniform sampler2D backgroundTexture;
uniform bool useBackgroundTexture;
uniform float lightIntensity;

void main(){
  vec3 lightDir=normalize(lightPosition-vPosition);
  vec3 viewDir=normalize(vViewDir);
  vec3 norm=normalize(vWorldNormal);
  vec3 reflectDir=reflect(-lightDir,norm);

  float fresnel=1.-max(dot(norm,viewDir),0.);

  float angle=dot(norm,lightDir)*.5+.5;

  float shift=fresnel*3.+angle*2.;

  float w1=.5+.5*cos(shift*6.28318);
  float w2=.5+.5*cos(shift*6.28318+2.094);
  float w3=.5+.5*cos(shift*6.28318+4.189);
  float total=w1+w2+w3+.001;
  w1/=total;w2/=total;w3/=total;

  vec3 _color=_color1*w1+_color2*w2+_color3*w3;

  float edgeShift=pow(fresnel,1.5);
  _color=mix(_color,_color.gbr,edgeShift*.4);

  float spec=0.;
  if(shininess>0.){
    float adjustedShininess=max(1.,shininess);
    float specIntensity=shininess/200.;
    spec=pow(max(dot(viewDir,reflectDir),0.),adjustedShininess)*specIntensity;
  }
  vec3 specular=specular_color*spec*1.3;

  vec3 finalColor=clamp(_color+specular,0.,1.);

  if(lightIntensity>0.){
    float normalizedIntensity=clamp(lightIntensity/2.5,0.,3.);
    float rim=pow(fresnel,2.);
    vec3 emissionColor=finalColor*(.4+rim*.6);
    finalColor=clamp(finalColor+emissionColor*normalizedIntensity,0.,1.);
  }
  float alpha=opacity;

  if(useBackgroundTexture){
    vec3 backgroundColor=texture2D(backgroundTexture,vUv).rgb;
    finalColor=backgroundColor;
  }

  gl_FragColor=vec4(finalColor,alpha);
}
`;function cp(t){let e=t.opacity<.999;return new ve({vertexShader:ap,fragmentShader:lp,wireframe:t.wireframe,lights:!1,transparent:e,depthWrite:!e,uniforms:{lightPosition:{value:new P(t.lightPosition.x,t.lightPosition.y,t.lightPosition.z)},shininess:{value:t.shininess},specular_color:{value:new L(16777215)},_color1:{value:new L(t.color1)},_color2:{value:new L(t.color2)},_color3:{value:new L(t.color3)},opacity:{value:t.opacity},backgroundTexture:{value:null},useBackgroundTexture:{value:!1},lightIntensity:{value:0}}})}var hp=`varying vec3 vNormal;
varying vec3 vPosition;
varying vec2 vUv;

void main(){
  vNormal=normalize(normalMatrix*normal);
  vPosition=position;
  vUv=uv;
  gl_Position=projectionMatrix*modelViewMatrix*vec4(position,1.);
}
`;var up=`varying vec3 vNormal;
varying vec3 vPosition;
varying vec2 vUv;
uniform vec3 _color1;
uniform vec3 _color2;
uniform vec3 _color3;
uniform vec3 lightPosition;
uniform vec3 specular_color;
uniform float shininess;
uniform float opacity;
uniform sampler2D backgroundTexture;
uniform bool useBackgroundTexture;
uniform float lightIntensity;

void main(){
  vec3 lightDir=normalize(lightPosition-vPosition);
  vec3 viewDir=normalize(-vPosition);
  vec3 reflectDir=reflect(-lightDir,vNormal);
  float spec=0.;
  if(shininess>0.){
    float adjustedShininess=max(1.,shininess);
    float specIntensity=shininess/200.;
    spec=pow(max(dot(viewDir,reflectDir),0.),adjustedShininess)*specIntensity;
  }
  vec3 specular=specular_color*spec;

  float angle=atan(vPosition.z,vPosition.x);
  float twist=angle+vPosition.y*4.5;
  float phase=twist*1.5;
  vec3 weights=.5+.5*vec3(cos(phase),cos(phase-2.09439510239),cos(phase-4.18879020479));
  float total=weights.x+weights.y+weights.z+0.0001;
  weights/=total;
  vec3 _color=_color1*weights.x+_color2*weights.y+_color3*weights.z;

  vec3 finalColor=clamp(_color+specular,0.,1.);

  if(lightIntensity>0.){
    float normalizedIntensity=clamp(lightIntensity/2.5,0.,3.);
    float rim=pow(1.-max(dot(normalize(vNormal),viewDir),0.),2.);
    vec3 emissionColor=finalColor*(.4+rim*.6);
    finalColor=clamp(finalColor+emissionColor*normalizedIntensity,0.,1.);
  }
  float alpha=opacity;

  if(useBackgroundTexture){
    vec3 backgroundColor=texture2D(backgroundTexture,vUv).rgb;
    finalColor=backgroundColor;
  }

  gl_FragColor=vec4(finalColor,alpha);
}
`;function dp(t){let e=t.opacity<.999;return new ve({vertexShader:hp,fragmentShader:up,wireframe:t.wireframe,lights:!1,transparent:e,depthWrite:!e,uniforms:{lightPosition:{value:new P(t.lightPosition.x,t.lightPosition.y,t.lightPosition.z)},shininess:{value:t.shininess},specular_color:{value:new L(16777215)},_color1:{value:new L(t.color1)},_color2:{value:new L(t.color2)},_color3:{value:new L(t.color3)},opacity:{value:t.opacity},backgroundTexture:{value:null},useBackgroundTexture:{value:!1},lightIntensity:{value:0}}})}var fp=`varying vec3 vNormal;
varying vec3 vPosition;
varying vec2 vUv;

void main(){
  vNormal=normalize(normalMatrix*normal);
  vPosition=position;
  vUv=uv;
  gl_Position=projectionMatrix*modelViewMatrix*vec4(position,1.);
}
`;var pp=`varying vec3 vNormal;
varying vec3 vPosition;
varying vec2 vUv;
uniform vec3 _color1;
uniform vec3 _color2;
uniform vec3 _color3;
uniform vec3 lightPosition;
uniform vec3 specular_color;
uniform float shininess;
uniform float opacity;
uniform sampler2D backgroundTexture;
uniform bool useBackgroundTexture;
uniform float lightIntensity;
uniform float uTime;

void main(){
  vec3 lightDir=normalize(lightPosition-vPosition);
  vec3 viewDir=normalize(-vPosition);
  vec3 reflectDir=reflect(-lightDir,vNormal);
  float spec=0.;
  if(shininess>0.){
    float adjustedShininess=max(1.,shininess);
    float specIntensity=shininess/200.;
    spec=pow(max(dot(viewDir,reflectDir),0.),adjustedShininess)*specIntensity;
  }
  vec3 specular=specular_color*spec;

  float t=uTime*.15;

  float p1=sin(vPosition.x*2.5+t*1.3)*cos(vPosition.y*2.8-t*.9)+sin(vPosition.z*2.2+t*1.1);
  float p2=cos(vPosition.y*3.1-t*1.5)*sin(vPosition.z*2.6+t*1.2)+cos(vPosition.x*2.9-t*.8);
  float p3=sin(vPosition.z*2.7+t*1.7)*cos(vPosition.x*3.0-t*1.4)+sin(vPosition.y*2.4+t*1.0);

  float w1=p1*.5+.5;
  float w2=p2*.5+.5;
  float w3=p3*.5+.5;
  float total=w1+w2+w3+.001;
  w1/=total;w2/=total;w3/=total;

  vec3 _color=_color1*w1+_color2*w2+_color3*w3;

  vec3 finalColor=clamp(_color+specular,0.,1.);

  if(lightIntensity>0.){
    float normalizedIntensity=clamp(lightIntensity/2.5,0.,3.);
    float rim=pow(1.-max(dot(normalize(vNormal),viewDir),0.),2.);
    vec3 emissionColor=finalColor*(.4+rim*.6);
    finalColor=clamp(finalColor+emissionColor*normalizedIntensity,0.,1.);
  }
  float alpha=opacity;

  if(useBackgroundTexture){
    vec3 backgroundColor=texture2D(backgroundTexture,vUv).rgb;
    finalColor=backgroundColor;
  }

  gl_FragColor=vec4(finalColor,alpha);
}
`;function mp(t){let e=t.opacity<.999;return new ve({vertexShader:fp,fragmentShader:pp,wireframe:t.wireframe,lights:!1,transparent:e,depthWrite:!e,uniforms:{lightPosition:{value:new P(t.lightPosition.x,t.lightPosition.y,t.lightPosition.z)},shininess:{value:t.shininess},specular_color:{value:new L(16777215)},_color1:{value:new L(t.color1)},_color2:{value:new L(t.color2)},_color3:{value:new L(t.color3)},opacity:{value:t.opacity},backgroundTexture:{value:null},useBackgroundTexture:{value:!1},lightIntensity:{value:0},uTime:{value:0}}})}var gp=`varying vec3 vNormal;
varying vec3 vPosition;
varying vec2 vUv;

void main(){
  vNormal=normalize(normalMatrix*normal);
  vPosition=position;
  vUv=uv;
  gl_Position=projectionMatrix*modelViewMatrix*vec4(position,1.);
}
`;var vp=`varying vec3 vNormal;
varying vec3 vPosition;
varying vec2 vUv;
uniform vec3 _color1;
uniform vec3 _color2;
uniform vec3 _color3;
uniform vec3 lightPosition;
uniform vec3 specular_color;
uniform float shininess;
uniform float opacity;
uniform sampler2D backgroundTexture;
uniform bool useBackgroundTexture;
uniform float lightIntensity;

void main(){
  vec3 lightDir=normalize(lightPosition-vPosition);
  vec3 viewDir=normalize(-vPosition);
  vec3 reflectDir=reflect(-lightDir,vNormal);
  float spec=0.;
  if(shininess>0.){
    float adjustedShininess=max(1.,shininess);
    float specIntensity=shininess/200.;
    spec=pow(max(dot(viewDir,reflectDir),0.),adjustedShininess)*specIntensity;
  }
  vec3 specular=specular_color*spec;

  float t=(vPosition.y+1.)*.5;
  t=clamp(t,0.,1.);

  vec3 _color;
  if(t<.5){
    _color=mix(_color3,_color2,smoothstep(0.,1.,t*2.));
  }else{
    _color=mix(_color2,_color1,smoothstep(0.,1.,(t-.5)*2.));
  }

  vec3 finalColor=clamp(_color+specular,0.,1.);

  if(lightIntensity>0.){
    float normalizedIntensity=clamp(lightIntensity/2.5,0.,3.);
    float rim=pow(1.-max(dot(normalize(vNormal),viewDir),0.),2.);
    vec3 emissionColor=finalColor*(.4+rim*.6);
    finalColor=clamp(finalColor+emissionColor*normalizedIntensity,0.,1.);
  }
  float alpha=opacity;

  if(useBackgroundTexture){
    vec3 backgroundColor=texture2D(backgroundTexture,vUv).rgb;
    finalColor=backgroundColor;
  }

  gl_FragColor=vec4(finalColor,alpha);
}
`;function yp(t){let e=t.opacity<.999;return new ve({vertexShader:gp,fragmentShader:vp,wireframe:t.wireframe,lights:!1,transparent:e,depthWrite:!e,uniforms:{lightPosition:{value:new P(t.lightPosition.x,t.lightPosition.y,t.lightPosition.z)},shininess:{value:t.shininess},specular_color:{value:new L(16777215)},_color1:{value:new L(t.color1)},_color2:{value:new L(t.color2)},_color3:{value:new L(t.color3)},opacity:{value:t.opacity},backgroundTexture:{value:null},useBackgroundTexture:{value:!1},lightIntensity:{value:0}}})}var xp=`varying vec3 vNormal;
varying vec3 vPosition;
varying vec2 vUv;

void main(){
  vNormal=normalize(normalMatrix*normal);
  vPosition=position;
  vUv=uv;
  gl_Position=projectionMatrix*modelViewMatrix*vec4(position,1.);
}
`;var _p=`varying vec3 vNormal;
varying vec3 vPosition;
varying vec2 vUv;
uniform vec3 _color1;
uniform vec3 _color2;
uniform vec3 _color3;
uniform vec3 lightPosition;
uniform vec3 specular_color;
uniform float shininess;
uniform float opacity;
uniform sampler2D backgroundTexture;
uniform bool useBackgroundTexture;
uniform float lightIntensity;

void main(){
  vec3 norm=normalize(vNormal);
  vec3 lightDir=normalize(lightPosition-vPosition);
  vec3 viewDir=normalize(-vPosition);
  float w=.55;
  float ndl=dot(norm,lightDir);
  float diff=max((ndl+w)/(1.+w),0.);
  vec3 finalColor=_color1*diff+_color1*.06;
  finalColor=clamp(finalColor,0.,1.);
  if(lightIntensity>0.){
    float normalizedIntensity=clamp(lightIntensity/2.5,0.,3.);
    float rim=pow(1.-max(dot(norm,viewDir),0.),2.);
    vec3 emissionColor=finalColor*(.4+rim*.6);
    finalColor=clamp(finalColor+emissionColor*normalizedIntensity,0.,1.);
  }
  float alpha=opacity;
  if(useBackgroundTexture){
    vec3 backgroundColor=texture2D(backgroundTexture,vUv).rgb;
    finalColor=backgroundColor;
  }
  gl_FragColor=vec4(finalColor,alpha);
}
`;function bp(t){let e=t.opacity<.999;return new ve({vertexShader:xp,fragmentShader:_p,wireframe:t.wireframe,lights:!1,transparent:e,depthWrite:!e,uniforms:{lightPosition:{value:new P(t.lightPosition.x,t.lightPosition.y,t.lightPosition.z)},shininess:{value:t.shininess},specular_color:{value:new L(16777215)},_color1:{value:new L(t.color1)},_color2:{value:new L(t.color2)},_color3:{value:new L(t.color3)},opacity:{value:t.opacity},backgroundTexture:{value:null},useBackgroundTexture:{value:!1},lightIntensity:{value:0}}})}var Sp=`varying vec3 vNormal;
varying vec3 vPosition;
varying vec2 vUv;

void main(){
  vNormal=normalize(normalMatrix*normal);
  vPosition=position;
  vUv=uv;
  gl_Position=projectionMatrix*modelViewMatrix*vec4(position,1.);
}
`;var Mp=`varying vec3 vNormal;
varying vec3 vPosition;
varying vec2 vUv;
uniform vec3 _color1;
uniform vec3 _color2;
uniform vec3 _color3;
uniform vec3 lightPosition;
uniform vec3 specular_color;
uniform float shininess;
uniform float opacity;
uniform sampler2D backgroundTexture;
uniform bool useBackgroundTexture;
uniform float lightIntensity;

void main(){
  vec3 norm=normalize(vNormal);
  vec3 lightDir=normalize(lightPosition-vPosition);
  vec3 viewDir=normalize(-vPosition);
  vec3 halfVec=normalize(lightDir+viewDir);
  float NdotL=max(dot(norm,lightDir),0.);
  float NdotH=max(dot(norm,halfVec),0.);
  float sh=max(1.,shininess*2.);
  float spec=pow(NdotH,sh)*(shininess/120.+.15);
  vec3 diff=_color1*NdotL+_color1*.08;
  vec3 finalColor=clamp(diff+specular_color*spec,0.,1.);
  if(lightIntensity>0.){
    float normalizedIntensity=clamp(lightIntensity/2.5,0.,3.);
    float rim=pow(1.-max(dot(norm,viewDir),0.),2.);
    vec3 emissionColor=finalColor*(.4+rim*.6);
    finalColor=clamp(finalColor+emissionColor*normalizedIntensity,0.,1.);
  }
  float alpha=opacity;
  if(useBackgroundTexture){
    vec3 backgroundColor=texture2D(backgroundTexture,vUv).rgb;
    finalColor=backgroundColor;
  }
  gl_FragColor=vec4(finalColor,alpha);
}
`;function wp(t){let e=t.opacity<.999;return new ve({vertexShader:Sp,fragmentShader:Mp,wireframe:t.wireframe,lights:!1,transparent:e,depthWrite:!e,uniforms:{lightPosition:{value:new P(t.lightPosition.x,t.lightPosition.y,t.lightPosition.z)},shininess:{value:t.shininess},specular_color:{value:new L(16777215)},_color1:{value:new L(t.color1)},_color2:{value:new L(t.color2)},_color3:{value:new L(t.color3)},opacity:{value:t.opacity},backgroundTexture:{value:null},useBackgroundTexture:{value:!1},lightIntensity:{value:0}}})}var Tp=`varying vec3 vNormal;
varying vec3 vPosition;
varying vec2 vUv;

void main(){
  vNormal=normalize(normalMatrix*normal);
  vPosition=position;
  vUv=uv;
  gl_Position=projectionMatrix*modelViewMatrix*vec4(position,1.);
}
`;var Ep=`varying vec3 vNormal;
varying vec3 vPosition;
varying vec2 vUv;
uniform vec3 _color1;
uniform vec3 _color2;
uniform vec3 _color3;
uniform vec3 lightPosition;
uniform vec3 specular_color;
uniform float shininess;
uniform float opacity;
uniform sampler2D backgroundTexture;
uniform bool useBackgroundTexture;
uniform float lightIntensity;

void main(){
  vec3 norm=normalize(vNormal);
  vec3 lightDir=normalize(lightPosition-vPosition);
  vec3 viewDir=normalize(-vPosition);
  vec3 halfVec=normalize(lightDir+viewDir);
  float NdotL=max(dot(norm,lightDir),0.);
  float NdotH=max(dot(norm,halfVec),0.);
  float NdotV=max(dot(norm,viewDir),0.);
  float sp=max(1.,shininess*.9);
  float spec=pow(NdotH,sp)*(shininess/90.+.2);
  vec3 specTint=_color1*spec;
  float fr=pow(1.-NdotV,3.2);
  vec3 refl=reflect(-viewDir,norm);
  float g=refl.y*.5+.5;
  vec3 envLo=_color1*.25;
  vec3 envHi=_color1*.95+vec3(.04,.05,.06);
  vec3 envGrad=mix(envLo,envHi,g);
  vec3 finalColor=_color1*NdotL*.18+specTint+envGrad*fr*.55;
  finalColor=clamp(finalColor,0.,1.);
  if(lightIntensity>0.){
    float normalizedIntensity=clamp(lightIntensity/2.5,0.,3.);
    float rim=pow(1.-max(dot(norm,viewDir),0.),2.);
    vec3 emissionColor=finalColor*(.4+rim*.6);
    finalColor=clamp(finalColor+emissionColor*normalizedIntensity,0.,1.);
  }
  float alpha=opacity;
  if(useBackgroundTexture){
    vec3 backgroundColor=texture2D(backgroundTexture,vUv).rgb;
    finalColor=backgroundColor;
  }
  gl_FragColor=vec4(finalColor,alpha);
}
`;function Ap(t){let e=t.opacity<.999;return new ve({vertexShader:Tp,fragmentShader:Ep,wireframe:t.wireframe,lights:!1,transparent:e,depthWrite:!e,uniforms:{lightPosition:{value:new P(t.lightPosition.x,t.lightPosition.y,t.lightPosition.z)},shininess:{value:t.shininess},specular_color:{value:new L(16777215)},_color1:{value:new L(t.color1)},_color2:{value:new L(t.color2)},_color3:{value:new L(t.color3)},opacity:{value:t.opacity},backgroundTexture:{value:null},useBackgroundTexture:{value:!1},lightIntensity:{value:0}}})}var Rp=`varying vec3 vNormal;
varying vec3 vPosition;
varying vec2 vUv;
varying vec3 vWorldNormal;
varying vec3 vViewDir;

void main(){
  vNormal=normalize(normalMatrix*normal);
  vPosition=position;
  vUv=uv;
  vec4 worldPos=modelViewMatrix*vec4(position,1.);
  vWorldNormal=normalize(normalMatrix*normal);
  vViewDir=normalize(-worldPos.xyz);
  gl_Position=projectionMatrix*worldPos;
}
`;var Cp=`varying vec3 vNormal;
varying vec3 vPosition;
varying vec2 vUv;
varying vec3 vWorldNormal;
varying vec3 vViewDir;
uniform vec3 _color1;
uniform vec3 _color2;
uniform vec3 _color3;
uniform vec3 lightPosition;
uniform vec3 specular_color;
uniform float shininess;
uniform float opacity;
uniform sampler2D backgroundTexture;
uniform bool useBackgroundTexture;
uniform float lightIntensity;

void main(){
  vec3 lightDir=normalize(lightPosition-vPosition);
  vec3 n=normalize(vWorldNormal);
  vec3 vd=normalize(vViewDir);
  float ndl=dot(n,lightDir);
  float wrap=clamp(ndl*.4+.6,0.,1.);
  float back=clamp(-ndl*.55+.52,0.,1.);
  vec3 warm=vec3(1.,.84,.74);
  vec3 base=_color1*wrap;
  vec3 thru=_color1*warm*back*.7;
  float edge=pow(1.-max(dot(n,vd),0.),2.2);
  vec3 transl=_color1*warm*edge*.45;
  vec3 finalColor=clamp(base+thru+transl,0.,1.);
  if(lightIntensity>0.){
    float normalizedIntensity=clamp(lightIntensity/2.5,0.,3.);
    float rim=pow(1.-max(dot(n,vd),0.),2.);
    vec3 emissionColor=finalColor*(.4+rim*.6);
    finalColor=clamp(finalColor+emissionColor*normalizedIntensity,0.,1.);
  }
  float alpha=opacity;
  if(useBackgroundTexture){
    vec3 backgroundColor=texture2D(backgroundTexture,vUv).rgb;
    finalColor=backgroundColor;
  }
  gl_FragColor=vec4(finalColor,alpha);
}
`;function Pp(t){return new ve({vertexShader:Rp,fragmentShader:Cp,wireframe:t.wireframe,lights:!1,transparent:!0,depthWrite:!1,uniforms:{lightPosition:{value:new P(t.lightPosition.x,t.lightPosition.y,t.lightPosition.z)},shininess:{value:t.shininess},specular_color:{value:new L(16777215)},_color1:{value:new L(t.color1)},_color2:{value:new L(t.color2)},_color3:{value:new L(t.color3)},opacity:{value:t.opacity},backgroundTexture:{value:null},useBackgroundTexture:{value:!1},lightIntensity:{value:0}}})}var Ip=`varying vec3 vNormal;
varying vec3 vPosition;
varying vec2 vUv;
varying vec3 vWorldNormal;
varying vec3 vViewDir;

void main(){
  vNormal=normalize(normalMatrix*normal);
  vPosition=position;
  vUv=uv;
  vec4 worldPos=modelViewMatrix*vec4(position,1.);
  vWorldNormal=normalize(normalMatrix*normal);
  vViewDir=normalize(-worldPos.xyz);
  gl_Position=projectionMatrix*worldPos;
}
`;var Dp=`varying vec3 vNormal;
varying vec3 vPosition;
varying vec2 vUv;
varying vec3 vWorldNormal;
varying vec3 vViewDir;
uniform vec3 _color1;
uniform vec3 _color2;
uniform vec3 _color3;
uniform vec3 lightPosition;
uniform vec3 specular_color;
uniform float shininess;
uniform float opacity;
uniform sampler2D backgroundTexture;
uniform bool useBackgroundTexture;
uniform float lightIntensity;

void main(){
  vec3 norm=normalize(vWorldNormal);
  vec3 viewDir=normalize(vViewDir);
  vec2 mcUv=norm.xy*.5+.5;
  float radial=length(mcUv-vec2(.5,.5))*1.8;
  float facing=pow(max(norm.z,0.),.2);
  float metal=pow(clamp(facing*(1.-radial*.85),0.,1.),.4);
  vec3 dark=vec3(.015,.015,.02)*_color1;
  vec3 bright=vec3(.98,.99,1.)*_color1;
  vec3 chrome=mix(dark,bright,metal);
  chrome=pow(chrome,vec3(.85));
  vec3 lightDir=normalize(lightPosition-vPosition);
  vec3 reflectDir=reflect(-lightDir,norm);
  float spec=pow(max(dot(viewDir,reflectDir),0.),max(shininess*.35,96.));
  vec3 finalColor=clamp(chrome+specular_color*spec*1.4,0.,1.);
  if(lightIntensity>0.){
    float normalizedIntensity=clamp(lightIntensity/2.5,0.,3.);
    float rim=pow(1.-max(dot(normalize(vNormal),viewDir),0.),2.);
    vec3 emissionColor=finalColor*(.4+rim*.6);
    finalColor=clamp(finalColor+emissionColor*normalizedIntensity,0.,1.);
  }
  float alpha=opacity;
  if(useBackgroundTexture){
    vec3 backgroundColor=texture2D(backgroundTexture,vUv).rgb;
    finalColor=backgroundColor;
  }
  gl_FragColor=vec4(finalColor,alpha);
}
`;function Lp(t){let e=t.opacity<.999;return new ve({vertexShader:Ip,fragmentShader:Dp,wireframe:t.wireframe,lights:!1,transparent:e,depthWrite:!e,uniforms:{lightPosition:{value:new P(t.lightPosition.x,t.lightPosition.y,t.lightPosition.z)},shininess:{value:t.shininess},specular_color:{value:new L(16777215)},_color1:{value:new L(t.color1)},_color2:{value:new L(t.color2)},_color3:{value:new L(t.color3)},opacity:{value:t.opacity},backgroundTexture:{value:null},useBackgroundTexture:{value:!1},lightIntensity:{value:0}}})}var Up=`varying vec3 vNormal;
varying vec3 vPosition;
varying vec2 vUv;
varying vec3 vWorldNormal;
varying vec3 vViewDir;

void main(){
  vNormal=normalize(normalMatrix*normal);
  vPosition=position;
  vUv=uv;
  vec4 worldPos=modelViewMatrix*vec4(position,1.);
  vWorldNormal=normalize(normalMatrix*normal);
  vViewDir=normalize(-worldPos.xyz);
  gl_Position=projectionMatrix*worldPos;
}
`;var Np=`varying vec3 vNormal;
varying vec3 vPosition;
varying vec2 vUv;
varying vec3 vWorldNormal;
varying vec3 vViewDir;
uniform vec3 _color1;
uniform vec3 _color2;
uniform vec3 _color3;
uniform vec3 lightPosition;
uniform vec3 specular_color;
uniform float shininess;
uniform float opacity;
uniform sampler2D backgroundTexture;
uniform bool useBackgroundTexture;
uniform float lightIntensity;

void main(){
  vec3 norm=normalize(vWorldNormal);
  vec3 viewDir=normalize(vViewDir);
  vec2 mcUv=norm.xy*.5+.5;
  float warmGrad=smoothstep(.2,.8,mcUv.x*.45+mcUv.y*.35+norm.z*.2);
  vec3 warm=vec3(1.,.88,.72);
  vec3 cool=vec3(.72,.78,.88);
  vec3 matcapTone=mix(cool,warm,warmGrad);
  vec3 earthy=vec3(.58,.42,.32);
  vec3 base=_color1*matcapTone;
  base=mix(base,base*earthy+vec3(.08,.05,.03),.22);
  float soft=pow(max(norm.z,0.),1.8)*.35+.65;
  vec3 lightDir=normalize(lightPosition-vPosition);
  vec3 reflectDir=reflect(-lightDir,norm);
  float spec=0.;
  if(shininess>0.){
    float s=max(1.,shininess*.08);
    spec=pow(max(dot(viewDir,reflectDir),0.),s)*(shininess/800.);
  }
  vec3 finalColor=clamp(base*soft+specular_color*spec,0.,1.);
  if(lightIntensity>0.){
    float normalizedIntensity=clamp(lightIntensity/2.5,0.,3.);
    float rim=pow(1.-max(dot(normalize(vNormal),viewDir),0.),2.);
    vec3 emissionColor=finalColor*(.4+rim*.6);
    finalColor=clamp(finalColor+emissionColor*normalizedIntensity,0.,1.);
  }
  float alpha=opacity;
  if(useBackgroundTexture){
    vec3 backgroundColor=texture2D(backgroundTexture,vUv).rgb;
    finalColor=backgroundColor;
  }
  gl_FragColor=vec4(finalColor,alpha);
}
`;function kp(t){let e=t.opacity<.999;return new ve({vertexShader:Up,fragmentShader:Np,wireframe:t.wireframe,lights:!1,transparent:e,depthWrite:!e,uniforms:{lightPosition:{value:new P(t.lightPosition.x,t.lightPosition.y,t.lightPosition.z)},shininess:{value:t.shininess},specular_color:{value:new L(16777215)},_color1:{value:new L(t.color1)},_color2:{value:new L(t.color2)},_color3:{value:new L(t.color3)},opacity:{value:t.opacity},backgroundTexture:{value:null},useBackgroundTexture:{value:!1},lightIntensity:{value:0}}})}var Fp=`varying vec3 vNormal;
varying vec3 vPosition;
varying vec2 vUv;
varying vec3 vWorldNormal;
varying vec3 vViewDir;

void main(){
  vNormal=normalize(normalMatrix*normal);
  vPosition=position;
  vUv=uv;
  vec4 worldPos=modelViewMatrix*vec4(position,1.);
  vWorldNormal=normalize(normalMatrix*normal);
  vViewDir=normalize(-worldPos.xyz);
  gl_Position=projectionMatrix*worldPos;
}
`;var zp=`varying vec3 vNormal;
varying vec3 vPosition;
varying vec2 vUv;
varying vec3 vWorldNormal;
varying vec3 vViewDir;
uniform vec3 _color1;
uniform vec3 _color2;
uniform vec3 _color3;
uniform vec3 lightPosition;
uniform vec3 specular_color;
uniform float shininess;
uniform float opacity;
uniform sampler2D backgroundTexture;
uniform bool useBackgroundTexture;
uniform float lightIntensity;

void main(){
  vec3 norm=normalize(vWorldNormal);
  vec3 viewDir=normalize(vViewDir);
  vec2 mcUv=norm.xy*.5+.5;
  float deep=length(mcUv-vec2(.45,.42))*1.6;
  float innerGlow=exp(-deep*2.2)*.45;
  vec3 deepCol=_color1*.32;
  vec3 brightCol=_color1*vec3(.85,1.05,.92);
  vec3 stone=mix(deepCol,brightCol,pow(max(norm.z,0.),1.4)*.55+.25);
  stone+=vec3(.15,.35,.22)*innerGlow;
  float fresnel=pow(1.-max(dot(norm,viewDir),0.),2.8);
  stone+=vec3(.5,.75,.65)*fresnel*.35;
  vec3 lightDir=normalize(lightPosition-vPosition);
  vec3 reflectDir=reflect(-lightDir,norm);
  float spec=0.;
  if(shininess>0.){
    float adj=max(1.,shininess*.2);
    spec=pow(max(dot(viewDir,reflectDir),0.),adj)*(shininess/350.);
  }
  vec3 finalColor=clamp(stone+specular_color*spec,0.,1.);
  if(lightIntensity>0.){
    float normalizedIntensity=clamp(lightIntensity/2.5,0.,3.);
    float rim=pow(1.-max(dot(normalize(vNormal),viewDir),0.),2.);
    vec3 emissionColor=finalColor*(.4+rim*.6);
    finalColor=clamp(finalColor+emissionColor*normalizedIntensity,0.,1.);
  }
  float alpha=opacity;
  if(useBackgroundTexture){
    vec3 backgroundColor=texture2D(backgroundTexture,vUv).rgb;
    finalColor=backgroundColor;
  }
  gl_FragColor=vec4(finalColor,alpha);
}
`;function Op(t){let e=t.opacity<.999;return new ve({vertexShader:Fp,fragmentShader:zp,wireframe:t.wireframe,lights:!1,transparent:e,depthWrite:!e,uniforms:{lightPosition:{value:new P(t.lightPosition.x,t.lightPosition.y,t.lightPosition.z)},shininess:{value:t.shininess},specular_color:{value:new L(16777215)},_color1:{value:new L(t.color1)},_color2:{value:new L(t.color2)},_color3:{value:new L(t.color3)},opacity:{value:t.opacity},backgroundTexture:{value:null},useBackgroundTexture:{value:!1},lightIntensity:{value:0}}})}var Bp=`varying vec3 vNormal;
varying vec3 vPosition;
varying vec2 vUv;
varying vec3 vWorldNormal;
varying vec3 vViewDir;

void main(){
  vNormal=normalize(normalMatrix*normal);
  vPosition=position;
  vUv=uv;
  vec4 worldPos=modelViewMatrix*vec4(position,1.);
  vWorldNormal=normalize(normalMatrix*normal);
  vViewDir=normalize(-worldPos.xyz);
  gl_Position=projectionMatrix*worldPos;
}
`;var Hp=`varying vec3 vNormal;
varying vec3 vPosition;
varying vec2 vUv;
varying vec3 vWorldNormal;
varying vec3 vViewDir;
uniform vec3 _color1;
uniform vec3 _color2;
uniform vec3 _color3;
uniform vec3 lightPosition;
uniform vec3 specular_color;
uniform float shininess;
uniform float opacity;
uniform sampler2D backgroundTexture;
uniform bool useBackgroundTexture;
uniform float lightIntensity;

void main(){
  vec3 norm=normalize(vWorldNormal);
  vec3 viewDir=normalize(vViewDir);
  vec2 mcu=norm.xy*.5+.5;
  float qu=floor(mcu.x*2.);
  float qv=floor(mcu.y*2.);
  float nz=max(norm.z,0.);
  float band=floor(qu*.5+qv*.5+nz*2.99);
  band=clamp(band,0.,2.);
  vec3 sh=_color1*.28;
  vec3 mid=_color1*.58;
  vec3 hi=_color1;
  vec3 finalColor=band<.5?sh:(band<1.5?mid:hi);
  finalColor=clamp(finalColor,0.,1.);
  if(lightIntensity>0.){
    float normalizedIntensity=clamp(lightIntensity/2.5,0.,3.);
    float rim=pow(1.-max(dot(normalize(vNormal),viewDir),0.),2.);
    vec3 emissionColor=finalColor*(.4+rim*.6);
    finalColor=clamp(finalColor+emissionColor*normalizedIntensity,0.,1.);
  }
  float alpha=opacity;
  if(useBackgroundTexture){
    vec3 backgroundColor=texture2D(backgroundTexture,vUv).rgb;
    finalColor=backgroundColor;
  }
  gl_FragColor=vec4(finalColor,alpha);
}
`;function Vp(t){let e=t.opacity<.999;return new ve({vertexShader:Bp,fragmentShader:Hp,wireframe:t.wireframe,lights:!1,transparent:e,depthWrite:!e,uniforms:{lightPosition:{value:new P(t.lightPosition.x,t.lightPosition.y,t.lightPosition.z)},shininess:{value:t.shininess},specular_color:{value:new L(16777215)},_color1:{value:new L(t.color1)},_color2:{value:new L(t.color2)},_color3:{value:new L(t.color3)},opacity:{value:t.opacity},backgroundTexture:{value:null},useBackgroundTexture:{value:!1},lightIntensity:{value:0}}})}var Gp=`varying vec3 vNormal;
varying vec3 vPosition;
varying vec2 vUv;
varying vec3 vWorldNormal;
varying vec3 vViewDir;

void main(){
  vNormal=normalize(normalMatrix*normal);
  vPosition=position;
  vUv=uv;
  vec4 worldPos=modelViewMatrix*vec4(position,1.);
  vWorldNormal=normalize(normalMatrix*normal);
  vViewDir=normalize(-worldPos.xyz);
  gl_Position=projectionMatrix*worldPos;
}
`;var Wp=`varying vec3 vNormal;
varying vec3 vPosition;
varying vec2 vUv;
varying vec3 vWorldNormal;
varying vec3 vViewDir;
uniform vec3 _color1;
uniform vec3 _color2;
uniform vec3 _color3;
uniform vec3 lightPosition;
uniform vec3 specular_color;
uniform float shininess;
uniform float opacity;
uniform sampler2D backgroundTexture;
uniform bool useBackgroundTexture;
uniform float lightIntensity;

void main(){
  vec3 norm=normalize(vWorldNormal);
  vec3 viewDir=normalize(vViewDir);
  vec2 mcUv=norm.xy*.5+.5;
  float ang=atan(mcUv.y-.5,mcUv.x-.5)+norm.z*.8;
  vec3 rainbow=.5+.5*vec3(cos(ang),cos(ang+2.094),cos(ang+4.189));
  vec3 holo=mix(_color1,rainbow,.65);
  float fresnel=pow(1.-max(dot(norm,viewDir),0.),2.2);
  holo+=vec3(.45,.75,1.)*fresnel*.85;
  vec3 finalColor=clamp(holo,0.,1.);
  if(lightIntensity>0.){
    float normalizedIntensity=clamp(lightIntensity/2.5,0.,3.);
    float rim=pow(1.-max(dot(normalize(vNormal),viewDir),0.),2.);
    vec3 emissionColor=finalColor*(.4+rim*.6);
    finalColor=clamp(finalColor+emissionColor*normalizedIntensity,0.,1.);
  }
  float alpha=opacity*mix(.7,1.,fresnel);
  if(useBackgroundTexture){
    vec3 backgroundColor=texture2D(backgroundTexture,vUv).rgb;
    finalColor=backgroundColor;
  }
  gl_FragColor=vec4(finalColor,alpha);
}
`;function Xp(t){return new ve({vertexShader:Gp,fragmentShader:Wp,wireframe:t.wireframe,lights:!1,transparent:!0,depthWrite:!1,uniforms:{lightPosition:{value:new P(t.lightPosition.x,t.lightPosition.y,t.lightPosition.z)},shininess:{value:t.shininess},specular_color:{value:new L(16777215)},_color1:{value:new L(t.color1)},_color2:{value:new L(t.color2)},_color3:{value:new L(t.color3)},opacity:{value:t.opacity},backgroundTexture:{value:null},useBackgroundTexture:{value:!1},lightIntensity:{value:0}}})}var qp=`varying vec3 vNormal;
varying vec3 vPosition;
varying vec2 vUv;
varying vec3 vWorldNormal;
varying vec3 vViewDir;

void main(){
  vNormal=normalize(normalMatrix*normal);
  vPosition=position;
  vUv=uv;
  vec4 worldPos=modelViewMatrix*vec4(position,1.);
  vWorldNormal=normalize(normalMatrix*normal);
  vViewDir=normalize(-worldPos.xyz);
  gl_Position=projectionMatrix*worldPos;
}
`;var Yp=`varying vec3 vNormal;
varying vec3 vPosition;
varying vec2 vUv;
varying vec3 vWorldNormal;
varying vec3 vViewDir;
uniform vec3 _color1;
uniform vec3 _color2;
uniform vec3 _color3;
uniform vec3 lightPosition;
uniform vec3 specular_color;
uniform float shininess;
uniform float opacity;
uniform sampler2D backgroundTexture;
uniform bool useBackgroundTexture;
uniform float lightIntensity;

void main(){
  vec3 lightDir=normalize(lightPosition-vPosition);
  float ndl=max(dot(normalize(vWorldNormal),lightDir),0.);
  float lit=step(.45,ndl);
  vec3 finalColor=mix(_color1*.4,_color1,lit);
  if(lightIntensity>0.){
    float normalizedIntensity=clamp(lightIntensity/2.5,0.,3.);
    float rim=pow(1.-max(dot(normalize(vWorldNormal),vViewDir),0.),2.);
    vec3 emissionColor=finalColor*(.4+rim*.6);
    finalColor=clamp(finalColor+emissionColor*normalizedIntensity,0.,1.);
  }
  float alpha=opacity;
  if(useBackgroundTexture){
    vec3 backgroundColor=texture2D(backgroundTexture,vUv).rgb;
    finalColor=backgroundColor;
  }
  gl_FragColor=vec4(finalColor,alpha);
}
`;function Zp(t){let e=t.opacity<.999;return new ve({vertexShader:qp,fragmentShader:Yp,wireframe:t.wireframe,lights:!1,transparent:e,depthWrite:!e,uniforms:{lightPosition:{value:new P(t.lightPosition.x,t.lightPosition.y,t.lightPosition.z)},shininess:{value:t.shininess},specular_color:{value:new L(16777215)},_color1:{value:new L(t.color1)},_color2:{value:new L(t.color2)},_color3:{value:new L(t.color3)},opacity:{value:t.opacity},backgroundTexture:{value:null},useBackgroundTexture:{value:!1},lightIntensity:{value:0}}})}var jp=`varying vec3 vNormal;
varying vec3 vPosition;
varying vec2 vUv;
varying vec3 vWorldNormal;
varying vec3 vViewDir;

void main(){
  vNormal=normalize(normalMatrix*normal);
  vPosition=position;
  vUv=uv;
  vec4 worldPos=modelViewMatrix*vec4(position,1.);
  vWorldNormal=normalize(normalMatrix*normal);
  vViewDir=normalize(-worldPos.xyz);
  gl_Position=projectionMatrix*worldPos;
}
`;var Kp=`varying vec3 vNormal;
varying vec3 vPosition;
varying vec2 vUv;
varying vec3 vWorldNormal;
varying vec3 vViewDir;
uniform vec3 _color1;
uniform vec3 _color2;
uniform vec3 _color3;
uniform vec3 lightPosition;
uniform vec3 specular_color;
uniform float shininess;
uniform float opacity;
uniform sampler2D backgroundTexture;
uniform bool useBackgroundTexture;
uniform float lightIntensity;

void main(){
  vec3 lightDir=normalize(lightPosition-vPosition);
  float nd=max(dot(normalize(vWorldNormal),lightDir),0.);
  float t=clamp(nd*4.,0.,3.999);
  float k0=floor(t);
  float k1=min(k0+1.,3.);
  float w=smoothstep(0.,.2,fract(t));
  vec3 b0=_color1*.3;
  vec3 b1=_color2;
  vec3 b2=mix(_color2,_color1,.6);
  vec3 b3=_color1;
  vec3 c0=mix(mix(mix(b0,b1,step(.5,k0)),b2,step(1.5,k0)),b3,step(2.5,k0));
  vec3 c1=mix(mix(mix(b0,b1,step(.5,k1)),b2,step(1.5,k1)),b3,step(2.5,k1));
  vec3 finalColor=mix(c0,c1,w);
  if(lightIntensity>0.){
    float normalizedIntensity=clamp(lightIntensity/2.5,0.,3.);
    float rim=pow(1.-max(dot(normalize(vWorldNormal),vViewDir),0.),2.);
    vec3 emissionColor=finalColor*(.4+rim*.6);
    finalColor=clamp(finalColor+emissionColor*normalizedIntensity,0.,1.);
  }
  float alpha=opacity;
  if(useBackgroundTexture){
    vec3 backgroundColor=texture2D(backgroundTexture,vUv).rgb;
    finalColor=backgroundColor;
  }
  gl_FragColor=vec4(finalColor,alpha);
}
`;function $p(t){let e=t.opacity<.999;return new ve({vertexShader:jp,fragmentShader:Kp,wireframe:t.wireframe,lights:!1,transparent:e,depthWrite:!e,uniforms:{lightPosition:{value:new P(t.lightPosition.x,t.lightPosition.y,t.lightPosition.z)},shininess:{value:t.shininess},specular_color:{value:new L(16777215)},_color1:{value:new L(t.color1)},_color2:{value:new L(t.color2)},_color3:{value:new L(t.color3)},opacity:{value:t.opacity},backgroundTexture:{value:null},useBackgroundTexture:{value:!1},lightIntensity:{value:0}}})}var Jp=`varying vec3 vNormal;
varying vec3 vPosition;
varying vec2 vUv;
varying vec3 vWorldNormal;
varying vec3 vViewDir;

void main(){
  vNormal=normalize(normalMatrix*normal);
  vPosition=position;
  vUv=uv;
  vec4 worldPos=modelViewMatrix*vec4(position,1.);
  vWorldNormal=normalize(normalMatrix*normal);
  vViewDir=normalize(-worldPos.xyz);
  gl_Position=projectionMatrix*worldPos;
}
`;var Qp=`varying vec3 vNormal;
varying vec3 vPosition;
varying vec2 vUv;
varying vec3 vWorldNormal;
varying vec3 vViewDir;
uniform vec3 _color1;
uniform vec3 _color2;
uniform vec3 _color3;
uniform vec3 lightPosition;
uniform vec3 specular_color;
uniform float shininess;
uniform float opacity;
uniform sampler2D backgroundTexture;
uniform bool useBackgroundTexture;
uniform float lightIntensity;

void main(){
  vec3 lightDir=normalize(lightPosition-vPosition);
  float n=max(dot(normalize(vWorldNormal),lightDir),0.);
  float cell=6.;
  vec2 g=mod(gl_FragCoord.xy,cell)-.5*cell;
  float d=length(g);
  float thresh=mix(cell*.48,cell*.1,n);
  float dotMask=step(d,thresh);
  vec3 finalColor=mix(_color2,_color1,dotMask);
  if(lightIntensity>0.){
    float normalizedIntensity=clamp(lightIntensity/2.5,0.,3.);
    float rim=pow(1.-max(dot(normalize(vWorldNormal),vViewDir),0.),2.);
    vec3 emissionColor=finalColor*(.4+rim*.6);
    finalColor=clamp(finalColor+emissionColor*normalizedIntensity,0.,1.);
  }
  float alpha=opacity;
  if(useBackgroundTexture){
    vec3 backgroundColor=texture2D(backgroundTexture,vUv).rgb;
    finalColor=backgroundColor;
  }
  gl_FragColor=vec4(finalColor,alpha);
}
`;function em(t){let e=t.opacity<.999;return new ve({vertexShader:Jp,fragmentShader:Qp,wireframe:t.wireframe,lights:!1,transparent:e,depthWrite:!e,uniforms:{lightPosition:{value:new P(t.lightPosition.x,t.lightPosition.y,t.lightPosition.z)},shininess:{value:t.shininess},specular_color:{value:new L(16777215)},_color1:{value:new L(t.color1)},_color2:{value:new L(t.color2)},_color3:{value:new L(t.color3)},opacity:{value:t.opacity},backgroundTexture:{value:null},useBackgroundTexture:{value:!1},lightIntensity:{value:0}}})}var tm=`varying vec3 vNormal;
varying vec3 vPosition;
varying vec2 vUv;
varying vec3 vWorldNormal;
varying vec3 vViewDir;

void main(){
  vNormal=normalize(normalMatrix*normal);
  vPosition=position;
  vUv=uv;
  vec4 worldPos=modelViewMatrix*vec4(position,1.);
  vWorldNormal=normalize(normalMatrix*normal);
  vViewDir=normalize(-worldPos.xyz);
  gl_Position=projectionMatrix*worldPos;
}
`;var im=`varying vec3 vNormal;
varying vec3 vPosition;
varying vec2 vUv;
varying vec3 vWorldNormal;
varying vec3 vViewDir;
uniform vec3 _color1;
uniform vec3 _color2;
uniform vec3 _color3;
uniform vec3 lightPosition;
uniform vec3 specular_color;
uniform float shininess;
uniform float opacity;
uniform sampler2D backgroundTexture;
uniform bool useBackgroundTexture;
uniform float lightIntensity;

void main(){
  vec3 lightDir=normalize(lightPosition-vPosition);
  vec3 n=normalize(vWorldNormal);
  vec3 v=normalize(vViewDir);
  float ndl=max(dot(n,lightDir),0.);
  vec3 base=_color1*(.3+.7*ndl);
  float fre=dot(n,v);
  float edge=smoothstep(.2,.55,1.-max(fre,0.));
  vec3 ol=_color1*.1;
  vec3 finalColor=mix(base,ol,edge);
  if(lightIntensity>0.){
    float normalizedIntensity=clamp(lightIntensity/2.5,0.,3.);
    float rim=pow(1.-max(dot(normalize(vWorldNormal),vViewDir),0.),2.);
    vec3 emissionColor=finalColor*(.4+rim*.6);
    finalColor=clamp(finalColor+emissionColor*normalizedIntensity,0.,1.);
  }
  float alpha=opacity;
  if(useBackgroundTexture){
    vec3 backgroundColor=texture2D(backgroundTexture,vUv).rgb;
    finalColor=backgroundColor;
  }
  gl_FragColor=vec4(finalColor,alpha);
}
`;function nm(t){let e=t.opacity<.999;return new ve({vertexShader:tm,fragmentShader:im,wireframe:t.wireframe,lights:!1,transparent:e,depthWrite:!e,uniforms:{lightPosition:{value:new P(t.lightPosition.x,t.lightPosition.y,t.lightPosition.z)},shininess:{value:t.shininess},specular_color:{value:new L(16777215)},_color1:{value:new L(t.color1)},_color2:{value:new L(t.color2)},_color3:{value:new L(t.color3)},opacity:{value:t.opacity},backgroundTexture:{value:null},useBackgroundTexture:{value:!1},lightIntensity:{value:0}}})}var AS={radial:gh,banded:$f,striped:ep,marble:np,fresnel:op,iridescent:cp,spiral:dp,plasma:mp,gradient:yp,matte:bp,glossy:wp,metallic:Ap,subsurface:Pp,chrome:Lp,clay:kp,jade:Op,"toon-matcap":Vp,hologram:Xp,flat:Zp,stepped:$p,halftone:em,outlined:nm};function sm(t,e){let i=AS[t];return i?i(e):gh(e)}function _i(t=0,e=1,i=2){return Number((Math.random()*(e-t)+t).toFixed(i))}function mt(){return"#"+Math.floor(Math.random()*16777215).toString(16).padStart(6,"0")}function yr(t=.5){return Math.random()<t}function vh(t){return Math.random().toString().slice(2,t+2)}function rm(t=12,e=12,i=12){return`${vh(t)}-${vh(e)}-${vh(i)}`}var om={spikes:{min:0,max:20,step:.1,digits:2,rMin:.15,rMax:4,default:.2},speed:{min:20,max:50,default:20},processing:{min:.4,max:1,default:.5},resolution:{min:120,max:220,default:180,step:1},skins:{presets:{radial:{wireframe:yr(.1),lightPosition:{x:1e3,y:2500,z:200},shininess:50,color1:mt(),color2:mt(),color3:mt(),opacity:1},banded:{wireframe:yr(.1),lightPosition:{x:800,y:2200,z:300},shininess:45,color1:mt(),color2:mt(),color3:mt(),opacity:1},striped:{wireframe:!1,lightPosition:{x:0,y:500,z:200},shininess:50,opacity:1,color1:"#ff0066",color2:"#00ff66",color3:"#6600ff"},marble:{wireframe:!1,lightPosition:{x:600,y:2e3,z:400},shininess:65,color1:mt(),color2:mt(),color3:mt(),opacity:1},fresnel:{wireframe:!1,lightPosition:{x:500,y:1800,z:500},shininess:120,color1:mt(),color2:mt(),color3:mt(),opacity:.9},iridescent:{wireframe:!1,lightPosition:{x:800,y:2200,z:300},shininess:90,color1:mt(),color2:mt(),color3:mt(),opacity:1},spiral:{wireframe:!1,lightPosition:{x:900,y:2400,z:250},shininess:55,color1:mt(),color2:mt(),color3:mt(),opacity:1},plasma:{wireframe:!1,lightPosition:{x:700,y:2e3,z:350},shininess:40,color1:mt(),color2:mt(),color3:mt(),opacity:1},gradient:{wireframe:!1,lightPosition:{x:500,y:2500,z:200},shininess:70,color1:mt(),color2:mt(),color3:mt(),opacity:1},matte:{wireframe:!1,lightPosition:{x:800,y:2e3,z:400},shininess:10,color1:"#7c8fa6",color2:"#7c8fa6",color3:"#7c8fa6",opacity:1},glossy:{wireframe:!1,lightPosition:{x:1e3,y:2500,z:300},shininess:150,color1:"#e84393",color2:"#e84393",color3:"#e84393",opacity:1},metallic:{wireframe:!1,lightPosition:{x:900,y:2200,z:350},shininess:120,color1:"#c0a060",color2:"#c0a060",color3:"#c0a060",opacity:1},subsurface:{wireframe:!1,lightPosition:{x:600,y:1800,z:500},shininess:30,color1:"#ff7675",color2:"#ff7675",color3:"#ff7675",opacity:.92},chrome:{wireframe:!1,lightPosition:{x:1e3,y:2500,z:200},shininess:180,color1:"#c0c0c0",color2:"#c0c0c0",color3:"#c0c0c0",opacity:1},clay:{wireframe:!1,lightPosition:{x:700,y:2e3,z:400},shininess:25,color1:"#d4a574",color2:"#d4a574",color3:"#d4a574",opacity:1},jade:{wireframe:!1,lightPosition:{x:800,y:2200,z:350},shininess:80,color1:"#2ecc71",color2:"#2ecc71",color3:"#2ecc71",opacity:1},"toon-matcap":{wireframe:!1,lightPosition:{x:900,y:2400,z:250},shininess:40,color1:"#6c5ce7",color2:"#6c5ce7",color3:"#6c5ce7",opacity:1},hologram:{wireframe:!1,lightPosition:{x:600,y:1800,z:500},shininess:100,color1:"#00cec9",color2:"#00cec9",color3:"#00cec9",opacity:.85},flat:{wireframe:!1,lightPosition:{x:800,y:2500,z:200},shininess:20,color1:"#fd79a8",color2:"#fd79a8",color3:"#fd79a8",opacity:1},stepped:{wireframe:!1,lightPosition:{x:800,y:2200,z:300},shininess:30,color1:"#0984e3",color2:"#74b9ff",color3:"#0984e3",opacity:1},halftone:{wireframe:!1,lightPosition:{x:900,y:2400,z:250},shininess:20,color1:"#2d3436",color2:"#dfe6e9",color3:"#2d3436",opacity:1},outlined:{wireframe:!1,lightPosition:{x:700,y:2e3,z:350},shininess:40,color1:"#00b894",color2:"#00b894",color3:"#00b894",opacity:1}}}};var am=class{_x=.5;_y=.5;mesh;camera;canvas;_animationId=null;constructor(t,e,i){this.mesh=t,this.camera=e,this.canvas=i}x(t){return this._x=Math.max(0,Math.min(1,t)),this.updatePosition(),this}y(t){return this._y=Math.max(0,Math.min(1,t)),this.updatePosition(),this}getX(){return this._x}getY(){return this._y}set(t,e){return this._x=Math.max(0,Math.min(1,t)),this._y=Math.max(0,Math.min(1,e)),this.updatePosition(),this}reset(){return this._x=.5,this._y=.5,this.updatePosition(),this}animateTo(t,e,i=600){this._animationId!==null&&(cancelAnimationFrame(this._animationId),this._animationId=null);let n=this._x,s=this._y,r=Math.max(0,Math.min(1,t)),o=Math.max(0,Math.min(1,e)),a=performance.now(),l=c=>{let h=c-a,d=Math.min(h/i,1),u=1-Math.pow(1-d,3);this._x=n+(r-n)*u,this._y=s+(o-s)*u,this.updatePosition(),d<1?this._animationId=requestAnimationFrame(l):this._animationId=null};return this._animationId=requestAnimationFrame(l),this}dispose(){this._animationId!==null&&(cancelAnimationFrame(this._animationId),this._animationId=null)}updatePosition(){let t=this.normalizedToWorld(this._x,this._y);this.mesh.position.x=t.x,this.mesh.position.y=t.y}normalizedToWorld(t,e){let i=(this.canvas.clientWidth||this.canvas.width)/(this.canvas.clientHeight||this.canvas.height),n=Math.abs(this.camera.position.z),s=this.camera.fov*(Math.PI/180),r=2*Math.tan(s/2)*n,o=r*i;return{x:(t-.5)*o,y:(e-.5)*r}}refresh(){this.updatePosition()}};var yh=60;function Pl(t){yh=Number.isFinite(t)&&t>0?t:0}function Ri(){let t=0;return(e=typeof performance>"u"?Date.now():performance.now())=>{if(!yh)return!0;let i=1e3/yh;return t&&e<t-1.5?!1:(t=t&&e-t<i?t+i:e+i,!0)}}var lm={POSITION:["byte","byte normalized","unsigned byte","unsigned byte normalized","short","short normalized","unsigned short","unsigned short normalized"],NORMAL:["byte normalized","short normalized"],TANGENT:["byte normalized","short normalized"],TEXCOORD:["byte","byte normalized","unsigned byte","short","short normalized","unsigned short"]},ts=class{constructor(){this.textureUtils=null,this.pluginCallbacks=[],this.register(function(e){return new Mh(e)}),this.register(function(e){return new wh(e)}),this.register(function(e){return new Rh(e)}),this.register(function(e){return new Ch(e)}),this.register(function(e){return new Ph(e)}),this.register(function(e){return new Ih(e)}),this.register(function(e){return new Th(e)}),this.register(function(e){return new Eh(e)}),this.register(function(e){return new Ah(e)}),this.register(function(e){return new Dh(e)}),this.register(function(e){return new Lh(e)}),this.register(function(e){return new Uh(e)}),this.register(function(e){return new Nh(e)}),this.register(function(e){return new kh(e)})}register(e){return this.pluginCallbacks.indexOf(e)===-1&&this.pluginCallbacks.push(e),this}unregister(e){return this.pluginCallbacks.indexOf(e)!==-1&&this.pluginCallbacks.splice(this.pluginCallbacks.indexOf(e),1),this}setTextureUtils(e){return this.textureUtils=e,this}parse(e,i,n,s){let r=new Sh,o=[];for(let a=0,l=this.pluginCallbacks.length;a<l;a++)o.push(this.pluginCallbacks[a](r));r.setPlugins(o),r.setTextureUtils(this.textureUtils),r.writeAsync(e,i,s).catch(n)}parseAsync(e,i){let n=this;return new Promise(function(s,r){n.parse(e,s,r,i)})}},$e={POINTS:0,LINES:1,LINE_LOOP:2,LINE_STRIP:3,TRIANGLES:4,TRIANGLE_STRIP:5,TRIANGLE_FAN:6,BYTE:5120,UNSIGNED_BYTE:5121,SHORT:5122,UNSIGNED_SHORT:5123,INT:5124,UNSIGNED_INT:5125,FLOAT:5126,ARRAY_BUFFER:34962,ELEMENT_ARRAY_BUFFER:34963,NEAREST:9728,LINEAR:9729,NEAREST_MIPMAP_NEAREST:9984,LINEAR_MIPMAP_NEAREST:9985,NEAREST_MIPMAP_LINEAR:9986,LINEAR_MIPMAP_LINEAR:9987,CLAMP_TO_EDGE:33071,MIRRORED_REPEAT:33648,REPEAT:10497},xh="KHR_mesh_quantization",Fi={};Fi[Nt]=$e.NEAREST;Fi[Fa]=$e.NEAREST_MIPMAP_NEAREST;Fi[Es]=$e.NEAREST_MIPMAP_LINEAR;Fi[Mt]=$e.LINEAR;Fi[fr]=$e.LINEAR_MIPMAP_NEAREST;Fi[yi]=$e.LINEAR_MIPMAP_LINEAR;Fi[Ti]=$e.CLAMP_TO_EDGE;Fi[Zs]=$e.REPEAT;Fi[js]=$e.MIRRORED_REPEAT;var cm={scale:"scale",position:"translation",quaternion:"rotation",morphTargetInfluences:"weights"},RS=new L,hm=12,CS=1179937895,PS=2,um=8,IS=1313821514,DS=5130562;function Cn(t,e){return t.length===e.length&&t.every(function(i,n){return i===e[n]})}function LS(t){return new TextEncoder().encode(t).buffer}function US(t){return Cn(t.elements,[1,0,0,0,0,1,0,0,0,0,1,0,0,0,0,1])}function NS(t,e,i){let n={min:new Array(t.itemSize).fill(Number.POSITIVE_INFINITY),max:new Array(t.itemSize).fill(Number.NEGATIVE_INFINITY)};for(let s=e;s<e+i;s++)for(let r=0;r<t.itemSize;r++){let o;t.itemSize>4?o=t.array[s*t.itemSize+r]:(r===0?o=t.getX(s):r===1?o=t.getY(s):r===2?o=t.getZ(s):r===3&&(o=t.getW(s)),t.normalized===!0&&(o=Be.normalize(o,t.array))),n.min[r]=Math.min(n.min[r],o),n.max[r]=Math.max(n.max[r],o)}return n}function dm(t){return Math.ceil(t/4)*4}function _h(t,e=0){let i=dm(t.byteLength);if(i!==t.byteLength){let n=new Uint8Array(i);if(n.set(new Uint8Array(t)),e!==0)for(let s=t.byteLength;s<i;s++)n[s]=e;return n.buffer}return t}function bh(){return typeof document>"u"&&typeof OffscreenCanvas<"u"?new OffscreenCanvas(1,1):document.createElement("canvas")}function kS(t,e){if(typeof OffscreenCanvas<"u"&&t instanceof OffscreenCanvas){let i;return e==="image/jpeg"?i=.92:e==="image/webp"&&(i=.8),t.convertToBlob({type:e,quality:i})}else return new Promise(i=>t.toBlob(i,e))}var Sh=class{constructor(){this.plugins=[],this.options={},this.pending=[],this.buffers=[],this.byteOffset=0,this.buffers=[],this.nodeMap=new Map,this.skins=[],this.extensionsUsed={},this.extensionsRequired={},this.uids=new Map,this.uid=0,this.json={asset:{version:"2.0",generator:"THREE.GLTFExporter r187"}},this.cache={meshes:new Map,attributes:new Map,attributesNormalized:new Map,materials:new Map,textures:new Map,images:new Map,normalMaps:new Map},this.textureUtils=null}setPlugins(e){this.plugins=e}setTextureUtils(e){this.textureUtils=e}async writeAsync(e,i,n={}){this.options=Object.assign({binary:!1,trs:!1,onlyVisible:!0,maxTextureSize:1/0,animations:[],includeCustomExtensions:!1,copyright:null},n),this.options.animations.length>0&&(this.options.trs=!0),await this.processInputAsync(e),await Promise.all(this.pending);let s=this,r=s.buffers,o=s.json;n=s.options;let a=s.extensionsUsed,l=s.extensionsRequired,c=new Blob(r,{type:"application/octet-stream"}),h=Object.keys(a),d=Object.keys(l);if(h.length>0&&(o.extensionsUsed=h),d.length>0&&(o.extensionsRequired=d),o.buffers&&o.buffers.length>0&&(o.buffers[0].byteLength=c.size),n.copyright&&(o.asset.copyright=n.copyright),n.binary===!0){let u=new FileReader;u.readAsArrayBuffer(c),u.onloadend=function(){let f=_h(u.result),g=new DataView(new ArrayBuffer(um));g.setUint32(0,f.byteLength,!0),g.setUint32(4,DS,!0);let y=_h(LS(JSON.stringify(o)),32),m=new DataView(new ArrayBuffer(um));m.setUint32(0,y.byteLength,!0),m.setUint32(4,IS,!0);let p=new ArrayBuffer(hm),x=new DataView(p);x.setUint32(0,CS,!0),x.setUint32(4,PS,!0);let E=hm+m.byteLength+y.byteLength+g.byteLength+f.byteLength;x.setUint32(8,E,!0);let _=new Blob([p,m,y,g,f],{type:"application/octet-stream"}),T=new FileReader;T.readAsArrayBuffer(_),T.onloadend=function(){i(T.result)}}}else if(o.buffers&&o.buffers.length>0){let u=new FileReader;u.readAsDataURL(c),u.onloadend=function(){let f=u.result;o.buffers[0].uri=f,i(o)}}else i(o)}serializeUserData(e,i){if(Object.keys(e.userData).length===0)return;let n=this.options,s=this.extensionsUsed;try{let r=JSON.parse(JSON.stringify(e.userData));if(n.includeCustomExtensions&&r.gltfExtensions){i.extensions===void 0&&(i.extensions={});for(let o in r.gltfExtensions)i.extensions[o]=r.gltfExtensions[o],s[o]=!0;delete r.gltfExtensions}Object.keys(r).length>0&&(i.extras=r)}catch(r){console.warn("THREE.GLTFExporter: userData of '"+e.name+"' won't be serialized because of JSON.stringify error - "+r.message)}}getUID(e,i=!1){if(this.uids.has(e)===!1){let s=new Map;s.set(!0,this.uid++),s.set(!1,this.uid++),this.uids.set(e,s)}return this.uids.get(e).get(i)}isNormalizedNormalAttribute(e){if(this.cache.attributesNormalized.has(e))return!1;let n=new P;for(let s=0,r=e.count;s<r;s++)if(Math.abs(n.fromBufferAttribute(e,s).length()-1)>5e-4)return!1;return!0}createNormalizedNormalAttribute(e){let i=this.cache;if(i.attributesNormalized.has(e))return i.attributesNormalized.get(e);let n=e.clone(),s=new P;for(let r=0,o=n.count;r<o;r++)s.fromBufferAttribute(n,r),s.x===0&&s.y===0&&s.z===0?s.setX(1):s.normalize(),n.setXYZ(r,s.x,s.y,s.z);return i.attributesNormalized.set(e,n),n}applyTextureTransform(e,i){let n=!1,s={};(i.offset.x!==0||i.offset.y!==0)&&(s.offset=i.offset.toArray(),n=!0),i.rotation!==0&&(s.rotation=i.rotation,n=!0),(i.repeat.x!==1||i.repeat.y!==1)&&(s.scale=i.repeat.toArray(),n=!0),n&&(e.extensions=e.extensions||{},e.extensions.KHR_texture_transform=s,this.extensionsUsed.KHR_texture_transform=!0)}async buildMetalRoughTextureAsync(e,i){if(e===i)return e;function n(f){return f.colorSpace===mi?function(y){return y<.04045?y*.0773993808:Math.pow(y*.9478672986+.0521327014,2.4)}:function(y){return y}}e instanceof Yn&&(e=await this.decompressTextureAsync(e)),i instanceof Yn&&(i=await this.decompressTextureAsync(i));let s=e?e.image:null,r=i?i.image:null,o=Math.max(s?s.width:0,r?r.width:0),a=Math.max(s?s.height:0,r?r.height:0),l=bh();l.width=o,l.height=a;let c=l.getContext("2d",{willReadFrequently:!0});c.fillStyle="#00ffff",c.fillRect(0,0,o,a);let h=c.getImageData(0,0,o,a);if(s){c.drawImage(s,0,0,o,a);let f=n(e),g=c.getImageData(0,0,o,a).data;for(let y=2;y<g.length;y+=4)h.data[y]=f(g[y]/256)*256}if(r){c.drawImage(r,0,0,o,a);let f=n(i),g=c.getImageData(0,0,o,a).data;for(let y=1;y<g.length;y+=4)h.data[y]=f(g[y]/256)*256}c.putImageData(h,0,0);let u=(e||i).clone();return u.source=new _n(l),u.colorSpace=xi,u.channel=(e||i).channel,e&&i&&e.channel!==i.channel&&console.warn("THREE.GLTFExporter: UV channels for metalnessMap and roughnessMap textures must match."),console.warn("THREE.GLTFExporter: Merged metalnessMap and roughnessMap textures."),u}async buildNormalMapTextureAsync(e,i,n){e instanceof Yn&&(e=await this.decompressTextureAsync(e));let s=e.image,r=bh();r.width=s.width,r.height=s.height;let o=r.getContext("2d",{willReadFrequently:!0});o.drawImage(s,0,0,r.width,r.height);let a=o.getImageData(0,0,r.width,r.height),l=a.data;for(let h=0;h<l.length;h+=4)i&&(l[h+0]=255-l[h+0]),n&&(l[h+1]=255-l[h+1]);o.putImageData(a,0,0);let c=e.clone();return c.source=new _n(r),c}async decompressTextureAsync(e,i=1/0){if(this.textureUtils===null)throw new Error("THREE.GLTFExporter: setTextureUtils() must be called to process compressed textures.");return await this.textureUtils.decompress(e,i)}processBuffer(e){let i=this.json,n=this.buffers;return i.buffers||(i.buffers=[{byteLength:0}]),n.push(e),0}processBufferView(e,i,n,s,r){let o=this.json;o.bufferViews||(o.bufferViews=[]);let a;switch(i){case $e.BYTE:case $e.UNSIGNED_BYTE:a=1;break;case $e.SHORT:case $e.UNSIGNED_SHORT:a=2;break;default:a=4}let l=e.itemSize*a;r===$e.ARRAY_BUFFER&&(l=Math.ceil(l/4)*4);let c=dm(s*l),h=new DataView(new ArrayBuffer(c)),d=0;for(let g=n;g<n+s;g++){for(let y=0;y<e.itemSize;y++){let m;e.itemSize>4?m=e.array[g*e.itemSize+y]:(y===0?m=e.getX(g):y===1?m=e.getY(g):y===2?m=e.getZ(g):y===3&&(m=e.getW(g)),e.normalized===!0&&(m=Be.normalize(m,e.array))),i===$e.FLOAT?h.setFloat32(d,m,!0):i===$e.INT?h.setInt32(d,m,!0):i===$e.UNSIGNED_INT?h.setUint32(d,m,!0):i===$e.SHORT?h.setInt16(d,m,!0):i===$e.UNSIGNED_SHORT?h.setUint16(d,m,!0):i===$e.BYTE?h.setInt8(d,m):i===$e.UNSIGNED_BYTE&&h.setUint8(d,m),d+=a}d%l!==0&&(d+=l-d%l)}let u={buffer:this.processBuffer(h.buffer),byteOffset:this.byteOffset,byteLength:c};return r!==void 0&&(u.target=r),r===$e.ARRAY_BUFFER&&(u.byteStride=l),this.byteOffset+=c,o.bufferViews.push(u),{id:o.bufferViews.length-1,byteLength:0}}processBufferViewImage(e){let i=this,n=i.json;return n.bufferViews||(n.bufferViews=[]),new Promise(function(s){let r=new FileReader;r.readAsArrayBuffer(e),r.onloadend=function(){let o=_h(r.result),a={buffer:i.processBuffer(o),byteOffset:i.byteOffset,byteLength:o.byteLength};i.byteOffset+=o.byteLength,s(n.bufferViews.push(a)-1)}})}processAccessor(e,i,n,s){let r=this.json,o={1:"SCALAR",2:"VEC2",3:"VEC3",4:"VEC4",9:"MAT3",16:"MAT4"},a;if(e.array.constructor===Float32Array)a=$e.FLOAT;else if(e.array.constructor===Int32Array)a=$e.INT;else if(e.array.constructor===Uint32Array)a=$e.UNSIGNED_INT;else if(e.array.constructor===Int16Array)a=$e.SHORT;else if(e.array.constructor===Uint16Array)a=$e.UNSIGNED_SHORT;else if(e.array.constructor===Int8Array)a=$e.BYTE;else if(e.array.constructor===Uint8Array)a=$e.UNSIGNED_BYTE;else throw new Error("THREE.GLTFExporter: Unsupported bufferAttribute component type: "+e.array.constructor.name);if(n===void 0&&(n=0),(s===void 0||s===1/0)&&(s=e.count),s===0)return null;let l=NS(e,n,s),c;i!==void 0&&(c=e===i.index?$e.ELEMENT_ARRAY_BUFFER:$e.ARRAY_BUFFER);let h=this.processBufferView(e,a,n,s,c),d={bufferView:h.id,byteOffset:h.byteOffset,componentType:a,count:s,max:l.max,min:l.min,type:o[e.itemSize]};return e.normalized===!0&&(d.normalized=!0),r.accessors||(r.accessors=[]),r.accessors.push(d)-1}processImage(e,i,n,s="image/png"){if(e!==null){let r=this,o=r.cache,a=r.json,l=r.options,c=r.pending;o.images.has(e)||o.images.set(e,{});let h=o.images.get(e),d=s+":flipY/"+n.toString();if(h[d]!==void 0)return h[d];a.images||(a.images=[]);let u={mimeType:s},f=bh();f.width=Math.min(e.width,l.maxTextureSize),f.height=Math.min(e.height,l.maxTextureSize);let g=f.getContext("2d",{willReadFrequently:!0});if(n===!0&&(g.translate(0,f.height),g.scale(1,-1)),e.data!==void 0){i!==ki&&console.error("GLTFExporter: Only RGBAFormat is supported.",i),(e.width>l.maxTextureSize||e.height>l.maxTextureSize)&&console.warn("GLTFExporter: Image size is bigger than maxTextureSize",e);let m=new Uint8ClampedArray(e.height*e.width*4);for(let p=0;p<m.length;p+=4)m[p+0]=e.data[p+0],m[p+1]=e.data[p+1],m[p+2]=e.data[p+2],m[p+3]=e.data[p+3];g.putImageData(new ImageData(m,e.width,e.height),0,0)}else if(typeof HTMLImageElement<"u"&&e instanceof HTMLImageElement||typeof HTMLCanvasElement<"u"&&e instanceof HTMLCanvasElement||typeof ImageBitmap<"u"&&e instanceof ImageBitmap||typeof OffscreenCanvas<"u"&&e instanceof OffscreenCanvas)g.drawImage(e,0,0,f.width,f.height);else throw new Error("THREE.GLTFExporter: Invalid image type. Use HTMLImageElement, HTMLCanvasElement, ImageBitmap or OffscreenCanvas.");l.binary===!0?c.push(kS(f,s).then(m=>r.processBufferViewImage(m)).then(m=>{u.bufferView=m})):u.uri=er.getDataURL(f,s);let y=a.images.push(u)-1;return h[d]=y,y}else throw new Error("THREE.GLTFExporter: No valid image data found. Unable to process texture.")}processSampler(e){let i=this.json;i.samplers||(i.samplers=[]);let n={magFilter:Fi[e.magFilter],minFilter:Fi[e.minFilter],wrapS:Fi[e.wrapS],wrapT:Fi[e.wrapT]};return i.samplers.push(n)-1}async processTextureAsync(e){let n=this.options,s=this.cache,r=this.json;if(s.textures.has(e))return s.textures.get(e);r.textures||(r.textures=[]),e instanceof Yn&&(e=await this.decompressTextureAsync(e,n.maxTextureSize));let o=e.userData.mimeType,a=this.processImage(e.image,e.format,e.flipY,o),l={sampler:this.processSampler(e)};o==="image/webp"?(l.extensions=l.extensions||{},l.extensions.EXT_texture_webp={source:a},this.extensionsUsed.EXT_texture_webp=!0,this.extensionsRequired.EXT_texture_webp=!0):l.source=a,e.name&&(l.name=e.name),await this._invokeAllAsync(async function(h){h.writeTexture&&await h.writeTexture(e,l)});let c=r.textures.push(l)-1;return s.textures.set(e,c),c}async processMaterialAsync(e,i){let n=this.cache,s=this.json,r=i!==void 0&&i.hasAttribute("tangent"),o=e.normalMap?e.uuid+":"+r:e.uuid;if(n.materials.has(o))return n.materials.get(o);if(e.isShaderMaterial)return console.warn("GLTFExporter: THREE.ShaderMaterial not supported."),null;s.materials||(s.materials=[]);let a={pbrMetallicRoughness:{}};e.isMeshStandardMaterial!==!0&&e.isMeshBasicMaterial!==!0&&console.warn("GLTFExporter: Use MeshStandardMaterial or MeshBasicMaterial for best results.");let l=e.color.toArray().concat([e.opacity]);if(Cn(l,[1,1,1,1])||(a.pbrMetallicRoughness.baseColorFactor=l),e.isMeshStandardMaterial?(a.pbrMetallicRoughness.metallicFactor=e.metalness,a.pbrMetallicRoughness.roughnessFactor=e.roughness):(a.pbrMetallicRoughness.metallicFactor=0,a.pbrMetallicRoughness.roughnessFactor=1),e.metalnessMap||e.roughnessMap){let h=await this.buildMetalRoughTextureAsync(e.metalnessMap,e.roughnessMap),d={index:await this.processTextureAsync(h),texCoord:h.channel};this.applyTextureTransform(d,h),a.pbrMetallicRoughness.metallicRoughnessTexture=d}if(e.map){let h={index:await this.processTextureAsync(e.map),texCoord:e.map.channel};this.applyTextureTransform(h,e.map),a.pbrMetallicRoughness.baseColorTexture=h}if(e.emissive){let h=e.emissive;if(Math.max(h.r,h.g,h.b)>0&&(a.emissiveFactor=e.emissive.toArray()),e.emissiveMap){let u={index:await this.processTextureAsync(e.emissiveMap),texCoord:e.emissiveMap.channel};this.applyTextureTransform(u,e.emissiveMap),a.emissiveTexture=u}}if(e.normalMap){let h=e.normalScale,d=h.x<0,u=r?h.y<0:h.y>0,f=e.normalMap;if(d||u){n.normalMaps.has(e.normalMap)===!1&&n.normalMaps.set(e.normalMap,{});let y=n.normalMaps.get(e.normalMap),m=`${d}:${u}`;y[m]===void 0&&(y[m]=await this.buildNormalMapTextureAsync(e.normalMap,d,u)),f=y[m]}let g={index:await this.processTextureAsync(f),texCoord:e.normalMap.channel};Math.abs(h.x)!==1&&(g.scale=Math.abs(h.x)),this.applyTextureTransform(g,e.normalMap),a.normalTexture=g}if(e.aoMap){let h={index:await this.processTextureAsync(e.aoMap),texCoord:e.aoMap.channel};e.aoMapIntensity!==1&&(h.strength=e.aoMapIntensity),this.applyTextureTransform(h,e.aoMap),a.occlusionTexture=h}e.transparent?a.alphaMode="BLEND":e.alphaTest>0&&(a.alphaMode="MASK",a.alphaCutoff=e.alphaTest),e.side===jt&&(a.doubleSided=!0),e.name!==""&&(a.name=e.name),this.serializeUserData(e,a),await this._invokeAllAsync(async function(h){h.writeMaterialAsync&&await h.writeMaterialAsync(e,a)});let c=s.materials.push(a)-1;return n.materials.set(o,c),c}async processMeshAsync(e){let i=this.cache,n=this.json,s=[e.geometry.uuid];if(Array.isArray(e.material))for(let _=0,T=e.material.length;_<T;_++)s.push(e.material[_].uuid);else s.push(e.material.uuid);let r=s.join(":");if(i.meshes.has(r))return i.meshes.get(r);let o=e.geometry,a;e.isLineSegments?a=$e.LINES:e.isLineLoop?a=$e.LINE_LOOP:e.isLine?a=$e.LINE_STRIP:e.isPoints?a=$e.POINTS:a=e.material.wireframe?$e.LINES:$e.TRIANGLES;let l={},c={},h=[],d=[],u={uv:"TEXCOORD_0",uv1:"TEXCOORD_1",uv2:"TEXCOORD_2",uv3:"TEXCOORD_3",color:"COLOR_0",skinWeight:"WEIGHTS_0",skinIndex:"JOINTS_0"},f=o.getAttribute("normal");f!==void 0&&!this.isNormalizedNormalAttribute(f)&&(console.warn("THREE.GLTFExporter: Creating normalized normal attribute from the non-normalized one."),o.setAttribute("normal",this.createNormalizedNormalAttribute(f)));let g=null;for(let _ in o.attributes){if(_.slice(0,5)==="morph")continue;let T=o.attributes[_];if(_=u[_]||_.toUpperCase(),!/^(POSITION|NORMAL|TANGENT|TEXCOORD_\d+|COLOR_\d+|JOINTS_\d+|WEIGHTS_\d+)$/.test(_)&&!_.startsWith("_")&&(_="_"+_),i.attributes.has(this.getUID(T))){c[_]=i.attributes.get(this.getUID(T));continue}g=null;let v=T.array;_==="JOINTS_0"&&!(v instanceof Uint16Array)&&!(v instanceof Uint8Array)?(console.warn('GLTFExporter: Attribute "skinIndex" converted to type UNSIGNED_SHORT.'),g=ts.Utils.toTypedBufferAttribute(T,Uint16Array)):(v instanceof Uint32Array||v instanceof Int32Array)&&!_.startsWith("_")&&(console.warn(`GLTFExporter: Attribute "${_}" converted to type FLOAT.`),g=ts.Utils.toTypedBufferAttribute(T,Float32Array));let S=this.processAccessor(g||T,o);S!==null&&(_.startsWith("_")||this.detectMeshQuantization(_,T),c[_]=S,i.attributes.set(this.getUID(T),S))}if(f!==void 0&&o.setAttribute("normal",f),Object.keys(c).length===0)return null;if(e.morphTargetInfluences!==void 0&&e.morphTargetInfluences.length>0){let _=[],T=[],w={};if(e.morphTargetDictionary!==void 0)for(let v in e.morphTargetDictionary)w[e.morphTargetDictionary[v]]=v;for(let v=0;v<e.morphTargetInfluences.length;++v){let S={},I=!1;for(let C in o.morphAttributes){if(C!=="position"&&C!=="normal"){I||(console.warn("GLTFExporter: Only POSITION and NORMAL morph are supported."),I=!0);continue}let U=o.morphAttributes[C][v],k=C.toUpperCase(),O=o.attributes[C];if(i.attributes.has(this.getUID(U,!0))){S[k]=i.attributes.get(this.getUID(U,!0));continue}let R=U.clone();if(!o.morphTargetsRelative)for(let F=0,X=U.count;F<X;F++)for(let H=0;H<U.itemSize;H++)H===0&&R.setX(F,U.getX(F)-O.getX(F)),H===1&&R.setY(F,U.getY(F)-O.getY(F)),H===2&&R.setZ(F,U.getZ(F)-O.getZ(F)),H===3&&R.setW(F,U.getW(F)-O.getW(F));S[k]=this.processAccessor(R,o),i.attributes.set(this.getUID(O,!0),S[k])}d.push(S),_.push(e.morphTargetInfluences[v]),e.morphTargetDictionary!==void 0&&T.push(w[v])}l.weights=_,T.length>0&&(l.extras={},l.extras.targetNames=T)}let y=Array.isArray(e.material);if(y&&o.groups.length===0)return null;let m=!1;if(y&&o.index===null){let _=[];for(let T=0,w=o.attributes.position.count;T<w;T++)_[T]=T;o.setIndex(_),m=!0}let p=y?e.material:[e.material],x=y?o.groups:[{materialIndex:0,start:void 0,count:void 0}];for(let _=0,T=x.length;_<T;_++){let w={mode:a,attributes:c};if(this.serializeUserData(o,w),d.length>0&&(w.targets=d),o.index!==null){let S=this.getUID(o.index);(x[_].start!==void 0||x[_].count!==void 0)&&(S+=":"+x[_].start+":"+x[_].count),i.attributes.has(S)?w.indices=i.attributes.get(S):(w.indices=this.processAccessor(o.index,o,x[_].start,x[_].count),i.attributes.set(S,w.indices)),w.indices===null&&delete w.indices}let v=await this.processMaterialAsync(p[x[_].materialIndex],o);v!==null&&(w.material=v),h.push(w)}m===!0&&o.setIndex(null),l.primitives=h,n.meshes||(n.meshes=[]),await this._invokeAllAsync(function(_){_.writeMesh&&_.writeMesh(e,l)});let E=n.meshes.push(l)-1;return i.meshes.set(r,E),E}detectMeshQuantization(e,i){if(this.extensionsUsed[xh])return;let n;switch(i.array.constructor){case Int8Array:n="byte";break;case Uint8Array:n="unsigned byte";break;case Int16Array:n="short";break;case Uint16Array:n="unsigned short";break;default:return}i.normalized&&(n+=" normalized");let s=e.split("_",1)[0];lm[s]&&lm[s].includes(n)&&(this.extensionsUsed[xh]=!0,this.extensionsRequired[xh]=!0)}processCamera(e){let i=this.json;i.cameras||(i.cameras=[]);let n=e.isOrthographicCamera,s={type:n?"orthographic":"perspective"};return n?s.orthographic={xmag:e.right,ymag:e.top,zfar:e.far<=0?.001:e.far,znear:e.near<0?0:e.near}:s.perspective={aspectRatio:e.aspect,yfov:Be.degToRad(e.fov),zfar:e.far<=0?.001:e.far,znear:e.near<0?0:e.near},e.name!==""&&(s.name=e.type),i.cameras.push(s)-1}processAnimation(e,i){let n=this.json,s=this.nodeMap;n.animations||(n.animations=[]),e=ts.Utils.mergeMorphTargetTracks(e.clone(),i);let r=e.tracks,o=[],a=[];for(let c=0;c<r.length;++c){let h=r[c],d=dt.parseTrackName(h.name),u=dt.findNode(i,d.nodeName),f=cm[d.propertyName];if(d.objectName==="bones"&&(u.isSkinnedMesh===!0?u=u.skeleton.getBoneByName(d.objectIndex):u=void 0),!u||!f){console.warn('THREE.GLTFExporter: Could not export animation track "%s".',h.name);continue}let g=1,y=h.values.length/h.times.length;f===cm.morphTargetInfluences&&(y/=u.morphTargetInfluences.length);let m;h.createInterpolant.isInterpolantFactoryMethodGLTFCubicSpline===!0?(m="CUBICSPLINE",y/=3):h.getInterpolation()===_s?m="STEP":m="LINEAR",a.push({input:this.processAccessor(new Ve(h.times,g)),output:this.processAccessor(new Ve(h.values,y)),interpolation:m}),o.push({sampler:a.length-1,target:{node:s.get(u),path:f}})}let l={name:e.name||"clip_"+n.animations.length,samplers:a,channels:o};return this.serializeUserData(e,l),n.animations.push(l),n.animations.length-1}processSkin(e){let i=this.json,n=this.nodeMap,s=i.nodes[n.get(e)],r=e.skeleton;if(r===void 0)return null;let o=e.skeleton.bones[0];if(o===void 0)return null;let a=[],l=new Float32Array(r.bones.length*16),c=new at;for(let d=0;d<r.bones.length;++d)a.push(n.get(r.bones[d])),c.copy(r.boneInverses[d]),c.multiply(e.bindMatrix).toArray(l,d*16);return i.skins===void 0&&(i.skins=[]),i.skins.push({inverseBindMatrices:this.processAccessor(new Ve(l,16)),joints:a,skeleton:n.get(o)}),s.skin=i.skins.length-1}async processNodeAsync(e){let i=this.json,n=this.options,s=this.nodeMap;if(i.nodes||(i.nodes=[]),e.pivot!==null)return await this._processNodeWithPivotAsync(e);let r={};if(n.trs){let a=e.quaternion.toArray(),l=e.position.toArray(),c=e.scale.toArray();Cn(a,[0,0,0,1])||(r.rotation=a),Cn(l,[0,0,0])||(r.translation=l),Cn(c,[1,1,1])||(r.scale=c)}else e.matrixAutoUpdate&&e.updateMatrix(),US(e.matrix)===!1&&(r.matrix=e.matrix.elements);if(e.name!==""&&(r.name=String(e.name)),this.serializeUserData(e,r),e.isMesh||e.isLine||e.isPoints){let a=await this.processMeshAsync(e);a!==null&&(r.mesh=a)}else e.isCamera&&(r.camera=this.processCamera(e));e.isSkinnedMesh&&this.skins.push(e);let o=i.nodes.push(r)-1;if(s.set(e,o),e.children.length>0){let a=[];for(let l=0,c=e.children.length;l<c;l++){let h=e.children[l];if(h.visible||n.onlyVisible===!1){let d=await this.processNodeAsync(h);d!==null&&a.push(d)}}a.length>0&&(r.children=a)}return await this._invokeAllAsync(function(a){a.writeNode&&a.writeNode(e,r)}),o}async _processNodeWithPivotAsync(e){let i=this.json,n=this.options,s=this.nodeMap,r=e.pivot,o={},a=e.quaternion.toArray(),l=[e.position.x+r.x,e.position.y+r.y,e.position.z+r.z],c=e.scale.toArray();Cn(a,[0,0,0,1])||(o.rotation=a),Cn(l,[0,0,0])||(o.translation=l),Cn(c,[1,1,1])||(o.scale=c),o.extras={pivot:r.toArray()},e.name!==""&&(o.name=String(e.name)),this.serializeUserData(e,o);let h=i.nodes.push(o)-1;s.set(e,h);let d={},u=[-r.x,-r.y,-r.z];if(Cn(u,[0,0,0])||(d.translation=u),e.isMesh||e.isLine||e.isPoints){let y=await this.processMeshAsync(e);y!==null&&(d.mesh=y)}else e.isCamera&&(d.camera=this.processCamera(e));e.isSkinnedMesh&&this.skins.push(e);let g=[i.nodes.push(d)-1];if(e.children.length>0){let y=[];for(let m=0,p=e.children.length;m<p;m++){let x=e.children[m];if(x.visible||n.onlyVisible===!1){let E=await this.processNodeAsync(x);E!==null&&y.push(E)}}y.length>0&&(d.children=y)}return o.children=g,await this._invokeAllAsync(function(y){y.writeNode&&y.writeNode(e,o)}),h}async processSceneAsync(e){let i=this.json,n=this.options;i.scenes||(i.scenes=[],i.scene=0);let s={};e.name!==""&&(s.name=e.name),i.scenes.push(s);let r=[];for(let o=0,a=e.children.length;o<a;o++){let l=e.children[o];if(l.visible||n.onlyVisible===!1){let c=await this.processNodeAsync(l);c!==null&&r.push(c)}}r.length>0&&(s.nodes=r),this.serializeUserData(e,s)}async processObjectsAsync(e){let i=new Hn;i.name="AuxScene";for(let n=0;n<e.length;n++)i.children.push(e[n]);await this.processSceneAsync(i)}async processInputAsync(e){let i=this.options;e=e instanceof Array?e:[e],await this._invokeAllAsync(function(s){s.beforeParse&&s.beforeParse(e)});let n=[];for(let s=0;s<e.length;s++)e[s]instanceof Hn?await this.processSceneAsync(e[s]):n.push(e[s]);n.length>0&&await this.processObjectsAsync(n);for(let s=0;s<this.skins.length;++s)this.processSkin(this.skins[s]);if(e.length===1)for(let s=0;s<i.animations.length;++s)this.processAnimation(i.animations[s],e[0]);else for(let s=0;s<e.length;s++){let r=i.animations[s]||[];for(let o=0;o<r.length;++o)this.processAnimation(r[o],e[s])}await this._invokeAllAsync(function(s){s.afterParse&&s.afterParse(e)})}async _invokeAllAsync(e){for(let i=0,n=this.plugins.length;i<n;i++)await e(this.plugins[i])}},Mh=class{constructor(e){this.writer=e,this.name="KHR_lights_punctual"}writeNode(e,i){if(!e.isLight)return;if(!e.isDirectionalLight&&!e.isPointLight&&!e.isSpotLight){console.warn("THREE.GLTFExporter: Only directional, point, and spot lights are supported.",e);return}let n=this.writer,s=n.json,r=n.extensionsUsed,o={};e.name&&(o.name=e.name),o.color=e.color.toArray(),o.intensity=e.intensity,e.isDirectionalLight?o.type="directional":e.isPointLight?(o.type="point",e.distance>0&&(o.range=e.distance)):e.isSpotLight&&(o.type="spot",e.distance>0&&(o.range=e.distance),o.spot={},o.spot.innerConeAngle=(1-e.penumbra)*e.angle,o.spot.outerConeAngle=e.angle),e.decay!==void 0&&e.decay!==2&&console.warn("THREE.GLTFExporter: Light decay may be lost. glTF is physically-based, and expects light.decay=2."),e.target&&(e.target.parent!==e||e.target.position.x!==0||e.target.position.y!==0||e.target.position.z!==-1)&&console.warn("THREE.GLTFExporter: Light direction may be lost. For best results, make light.target a child of the light with position 0,0,-1."),r[this.name]||(s.extensions=s.extensions||{},s.extensions[this.name]={lights:[]},r[this.name]=!0);let a=s.extensions[this.name].lights;a.push(o),i.extensions=i.extensions||{},i.extensions[this.name]={light:a.length-1}}},wh=class{constructor(e){this.writer=e,this.name="KHR_materials_unlit"}async writeMaterialAsync(e,i){if(!e.isMeshBasicMaterial)return;let s=this.writer.extensionsUsed;i.extensions=i.extensions||{},i.extensions[this.name]={},s[this.name]=!0,i.pbrMetallicRoughness.metallicFactor=0,i.pbrMetallicRoughness.roughnessFactor=.9}},Th=class{constructor(e){this.writer=e,this.name="KHR_materials_clearcoat"}async writeMaterialAsync(e,i){if(!e.isMeshPhysicalMaterial||e.clearcoat===0)return;let n=this.writer,s=n.extensionsUsed,r={};if(r.clearcoatFactor=e.clearcoat,e.clearcoatMap){let o={index:await n.processTextureAsync(e.clearcoatMap),texCoord:e.clearcoatMap.channel};n.applyTextureTransform(o,e.clearcoatMap),r.clearcoatTexture=o}if(r.clearcoatRoughnessFactor=e.clearcoatRoughness,e.clearcoatRoughnessMap){let o={index:await n.processTextureAsync(e.clearcoatRoughnessMap),texCoord:e.clearcoatRoughnessMap.channel};n.applyTextureTransform(o,e.clearcoatRoughnessMap),r.clearcoatRoughnessTexture=o}if(e.clearcoatNormalMap){let o={index:await n.processTextureAsync(e.clearcoatNormalMap),texCoord:e.clearcoatNormalMap.channel};e.clearcoatNormalScale.x!==1&&(o.scale=e.clearcoatNormalScale.x),n.applyTextureTransform(o,e.clearcoatNormalMap),r.clearcoatNormalTexture=o}i.extensions=i.extensions||{},i.extensions[this.name]=r,s[this.name]=!0}},Eh=class{constructor(e){this.writer=e,this.name="KHR_materials_dispersion"}async writeMaterialAsync(e,i){if(!e.isMeshPhysicalMaterial||e.dispersion===0)return;let s=this.writer.extensionsUsed,r={};r.dispersion=e.dispersion,i.extensions=i.extensions||{},i.extensions[this.name]=r,s[this.name]=!0}},Ah=class{constructor(e){this.writer=e,this.name="KHR_materials_iridescence"}async writeMaterialAsync(e,i){if(!e.isMeshPhysicalMaterial||e.iridescence===0)return;let n=this.writer,s=n.extensionsUsed,r={};if(r.iridescenceFactor=e.iridescence,e.iridescenceMap){let o={index:await n.processTextureAsync(e.iridescenceMap),texCoord:e.iridescenceMap.channel};n.applyTextureTransform(o,e.iridescenceMap),r.iridescenceTexture=o}if(r.iridescenceIor=e.iridescenceIOR,r.iridescenceThicknessMinimum=e.iridescenceThicknessMinimum,r.iridescenceThicknessMaximum=e.iridescenceThicknessMaximum,e.iridescenceThicknessMap){let o={index:await n.processTextureAsync(e.iridescenceThicknessMap),texCoord:e.iridescenceThicknessMap.channel};n.applyTextureTransform(o,e.iridescenceThicknessMap),r.iridescenceThicknessTexture=o}i.extensions=i.extensions||{},i.extensions[this.name]=r,s[this.name]=!0}},Rh=class{constructor(e){this.writer=e,this.name="KHR_materials_transmission"}async writeMaterialAsync(e,i){if(!e.isMeshPhysicalMaterial||e.transmission===0)return;let n=this.writer,s=n.extensionsUsed,r={};if(r.transmissionFactor=e.transmission,e.transmissionMap){let o={index:await n.processTextureAsync(e.transmissionMap),texCoord:e.transmissionMap.channel};n.applyTextureTransform(o,e.transmissionMap),r.transmissionTexture=o}i.extensions=i.extensions||{},i.extensions[this.name]=r,s[this.name]=!0}},Ch=class{constructor(e){this.writer=e,this.name="KHR_materials_volume"}async writeMaterialAsync(e,i){if(!e.isMeshPhysicalMaterial||e.transmission===0)return;let n=this.writer,s=n.extensionsUsed,r={};if(r.thicknessFactor=e.thickness,e.thicknessMap){let o={index:await n.processTextureAsync(e.thicknessMap),texCoord:e.thicknessMap.channel};n.applyTextureTransform(o,e.thicknessMap),r.thicknessTexture=o}e.attenuationDistance!==1/0&&(r.attenuationDistance=e.attenuationDistance),r.attenuationColor=e.attenuationColor.toArray(),i.extensions=i.extensions||{},i.extensions[this.name]=r,s[this.name]=!0}},Ph=class{constructor(e){this.writer=e,this.name="KHR_materials_ior"}async writeMaterialAsync(e,i){if(!e.isMeshPhysicalMaterial||e.ior===1.5)return;let s=this.writer.extensionsUsed,r={};r.ior=e.ior,i.extensions=i.extensions||{},i.extensions[this.name]=r,s[this.name]=!0}},Ih=class{constructor(e){this.writer=e,this.name="KHR_materials_specular"}async writeMaterialAsync(e,i){if(!e.isMeshPhysicalMaterial||e.specularIntensity===1&&e.specularColor.equals(RS)&&!e.specularIntensityMap&&!e.specularColorMap)return;let n=this.writer,s=n.extensionsUsed,r={};if(e.specularIntensityMap){let o={index:await n.processTextureAsync(e.specularIntensityMap),texCoord:e.specularIntensityMap.channel};n.applyTextureTransform(o,e.specularIntensityMap),r.specularTexture=o}if(e.specularColorMap){let o={index:await n.processTextureAsync(e.specularColorMap),texCoord:e.specularColorMap.channel};n.applyTextureTransform(o,e.specularColorMap),r.specularColorTexture=o}r.specularFactor=e.specularIntensity,r.specularColorFactor=e.specularColor.toArray(),i.extensions=i.extensions||{},i.extensions[this.name]=r,s[this.name]=!0}},Dh=class{constructor(e){this.writer=e,this.name="KHR_materials_sheen"}async writeMaterialAsync(e,i){if(!e.isMeshPhysicalMaterial||e.sheen==0)return;let n=this.writer,s=n.extensionsUsed,r={};if(e.sheenRoughnessMap){let o={index:await n.processTextureAsync(e.sheenRoughnessMap),texCoord:e.sheenRoughnessMap.channel};n.applyTextureTransform(o,e.sheenRoughnessMap),r.sheenRoughnessTexture=o}if(e.sheenColorMap){let o={index:await n.processTextureAsync(e.sheenColorMap),texCoord:e.sheenColorMap.channel};n.applyTextureTransform(o,e.sheenColorMap),r.sheenColorTexture=o}r.sheenRoughnessFactor=e.sheenRoughness,r.sheenColorFactor=e.sheenColor.toArray(),i.extensions=i.extensions||{},i.extensions[this.name]=r,s[this.name]=!0}},Lh=class{constructor(e){this.writer=e,this.name="KHR_materials_anisotropy"}async writeMaterialAsync(e,i){if(!e.isMeshPhysicalMaterial||e.anisotropy==0)return;let n=this.writer,s=n.extensionsUsed,r={};if(e.anisotropyMap){let o={index:await n.processTextureAsync(e.anisotropyMap)};n.applyTextureTransform(o,e.anisotropyMap),r.anisotropyTexture=o}r.anisotropyStrength=e.anisotropy,r.anisotropyRotation=e.anisotropyRotation,i.extensions=i.extensions||{},i.extensions[this.name]=r,s[this.name]=!0}},Uh=class{constructor(e){this.writer=e,this.name="KHR_materials_emissive_strength"}async writeMaterialAsync(e,i){if(!e.isMeshStandardMaterial||e.emissiveIntensity===1)return;let s=this.writer.extensionsUsed,r={};r.emissiveStrength=e.emissiveIntensity,i.extensions=i.extensions||{},i.extensions[this.name]=r,s[this.name]=!0}},Nh=class{constructor(e){this.writer=e,this.name="EXT_materials_bump"}async writeMaterialAsync(e,i){if(!e.isMeshStandardMaterial||e.bumpScale===1&&!e.bumpMap)return;let n=this.writer,s=n.extensionsUsed,r={};if(e.bumpMap){let o={index:await n.processTextureAsync(e.bumpMap),texCoord:e.bumpMap.channel};n.applyTextureTransform(o,e.bumpMap),r.bumpTexture=o}r.bumpFactor=e.bumpScale,i.extensions=i.extensions||{},i.extensions[this.name]=r,s[this.name]=!0}},kh=class{constructor(e){this.writer=e,this.name="EXT_mesh_gpu_instancing"}writeNode(e,i){if(!e.isInstancedMesh)return;let n=this.writer,s=e,r=new Float32Array(s.count*3),o=new Float32Array(s.count*4),a=new Float32Array(s.count*3),l=new at,c=new P,h=new vi,d=new P;for(let f=0;f<s.count;f++)s.getMatrixAt(f,l),l.decompose(c,h,d),c.toArray(r,f*3),h.toArray(o,f*4),d.toArray(a,f*3);let u={TRANSLATION:n.processAccessor(new Ve(r,3)),ROTATION:n.processAccessor(new Ve(o,4)),SCALE:n.processAccessor(new Ve(a,3))};s.instanceColor&&(u._COLOR_0=n.processAccessor(s.instanceColor)),i.extensions=i.extensions||{},i.extensions[this.name]={attributes:u},n.extensionsUsed[this.name]=!0,n.extensionsRequired[this.name]=!0}};ts.Utils={insertKeyframe:function(t,e){let n=t.getValueSize(),s=new t.TimeBufferType(t.times.length+1),r=new t.ValueBufferType(t.values.length+n),o=t.createInterpolant(new t.ValueBufferType(n)),a;if(t.times.length===0){s[0]=e;for(let l=0;l<n;l++)r[l]=0;a=0}else if(e<t.times[0]){if(Math.abs(t.times[0]-e)<.001)return 0;s[0]=e,s.set(t.times,1),r.set(o.evaluate(e),0),r.set(t.values,n),a=0}else if(e>t.times[t.times.length-1]){if(Math.abs(t.times[t.times.length-1]-e)<.001)return t.times.length-1;s[s.length-1]=e,s.set(t.times,0),r.set(t.values,0),r.set(o.evaluate(e),t.values.length),a=s.length-1}else for(let l=0;l<t.times.length;l++){if(Math.abs(t.times[l]-e)<.001)return l;if(t.times[l]<e&&t.times[l+1]>e){s.set(t.times.slice(0,l+1),0),s[l+1]=e,s.set(t.times.slice(l+1),l+2),r.set(t.values.slice(0,(l+1)*n),0),r.set(o.evaluate(e),(l+1)*n),r.set(t.values.slice((l+1)*n),(l+2)*n),a=l+1;break}}return t.times=s,t.values=r,a},mergeMorphTargetTracks:function(t,e){let i=[],n={},s=t.tracks;for(let r=0;r<s.length;++r){let o=s[r],a=dt.parseTrackName(o.name),l=dt.findNode(e,a.nodeName);if(a.propertyName!=="morphTargetInfluences"||a.propertyIndex===void 0){i.push(o);continue}if(o.createInterpolant!==o.InterpolantFactoryMethodDiscrete&&o.createInterpolant!==o.InterpolantFactoryMethodLinear){if(o.createInterpolant.isInterpolantFactoryMethodGLTFCubicSpline)throw new Error("THREE.GLTFExporter: Cannot merge tracks with glTF CUBICSPLINE interpolation.");console.warn("THREE.GLTFExporter: Morph target interpolation mode not yet supported. Using LINEAR instead."),o=o.clone(),o.setInterpolation(Ks)}let c=l.morphTargetInfluences.length,h=l.morphTargetDictionary[a.propertyIndex];if(h===void 0)throw new Error("THREE.GLTFExporter: Morph target name not found: "+a.propertyIndex);let d;if(n[l.uuid]===void 0){d=o.clone();let f=new d.ValueBufferType(c*d.times.length);for(let g=0;g<d.times.length;g++)f[g*c+h]=d.values[g];d.name=(a.nodeName||"")+".morphTargetInfluences",d.values=f,n[l.uuid]=d,i.push(d);continue}let u=o.createInterpolant(new o.ValueBufferType(1));d=n[l.uuid];for(let f=0;f<d.times.length;f++)d.values[f*c+h]=u.evaluate(d.times[f]);for(let f=0;f<o.times.length;f++){let g=this.insertKeyframe(d,o.times[f]);d.values[g*c+h]=o.values[f]}}return t.tracks=i,t},toTypedBufferAttribute:function(t,e){let i=new Ve(new e(t.count*t.itemSize),t.itemSize,!1);if(!t.normalized&&!t.isInterleavedBufferAttribute)return i.array.set(t.array),i;for(let n=0,s=t.count;n<s;n++)for(let r=0;r<t.itemSize;r++)i.setComponent(n,r,t.getComponent(n,r));return i}};var fm=class{options;mesh;config=om;currentSkin;skins=new Map;animationFrameId=null;disposed=!1;displacement=null;lastFrameTime=0;lights=null;lightIntensity=0;touchPoints=[];clickEnabled=!1;cursorFollowEnabled=!1;cursorFollowSensitivity=1;pointerTarget={x:0,y:0};hasPointerInput=!1;pointerCleanup=null;touchStrength=1;touchDuration=1100;maxTouchPoints=5;onConversationToggle;onClick;onDoubleClick;onRightClick;onDoubleRightClick;lastRightClickTime=0;rightClickTimeout=null;isListening=!1;listeningTransition=0;isThinking=!1;thinkingTimeout=null;thinkingStartTime=0;thinkingTransition=0;thinkingDuration=1e4;transitionSpeed=.05;spikes={x:.2,y:.2,z:.2};amplitude={x:.8,y:.8,z:.8};time={x:1,y:1,z:1};rotation={x:0,y:0,z:0};prevMeshX=0;prevMeshY=0;smoothVelocityX=0;smoothVelocityY=0;liquidPhysics={velocityX:0,velocityY:0,stretch:.6};audioEffects={bassSpike:.55,midSpike:.58,highSpike:.35,enabled:!0,reactivity:1.45,sensitivity:.075,breathing:.035,responseSpeed:.65,transientBoost:.24,spikeDensity:1.18,rotateWhilePlaying:!0};colors={x:"#ff0000",y:"#00ff00",z:"#0000ff"};opacity=1;baseScale=3.2;dna="";backgroundTexture=null;glassModeEnabled=!1;position;constructor(t){this.options=t;let e=t.skin??"radial";this.currentSkin=e,this.initializeSkins(t.colors);let i=this.getSkinConfig(e);t.colors?this.colors={x:t.colors.x,y:t.colors.y,z:t.colors.z}:"color1"in i&&(this.colors={x:i.color1,y:i.color2,z:i.color3}),this.opacity=i.opacity??1,this.updateMaterialOpacity(this.opacity);let n=dh(t.resolution||this.config.resolution.default),s=this.skins.get(this.currentSkin)??this.skins.get("radial");if(!s)throw new Error("No blob skin materials available");this.mesh=new qe(n,s),this.updateMaterialOpacity(this.opacity),this.updateLightIntensityUniforms(),t.displacementWorker!==!1&&(this.displacement=Hf.create(this.mesh,qf)),this.position=new am(this.mesh,t.camera,t.renderer.domElement),t.spikes&&this.setSpikes(t.spikes.x,t.spikes.y,t.spikes.z),t.time&&this.setTime(t.time.x,t.time.y,t.time.z),t.rotation&&(this.rotation=t.rotation),t.shininess!==void 0&&this.setShininess(t.shininess),t.wireframe!==void 0&&this.setWireframe(t.wireframe),t.cursorFollow&&(this.setCursorFollowSensitivity(t.cursorFollow.sensitivity??1),this.setCursorFollowEnabled(t.cursorFollow.enabled??!1)),this.startAnimation()}getSkinConfig(t){let e=this.config.skins.presets[t];return e||this.config.skins.presets.radial}initializeSkins(t){let e=["radial","banded","striped","marble","fresnel","iridescent","spiral","plasma","gradient","matte","glossy","metallic","subsurface","chrome","clay","jade","toon-matcap","hologram","flat","stepped","halftone","outlined"],i=n=>t?{...n,color1:t.x,color2:t.y,color3:t.z}:n;for(let n of e){let s=this.getSkinConfig(n),r=sm(n,i(s));this.applyBackgroundTextureToMaterial(r),this.skins.set(n,r)}}applyBackgroundTextureToMaterial(t){t.uniforms&&(Object.prototype.hasOwnProperty.call(t.uniforms,"backgroundTexture")&&(t.uniforms.backgroundTexture.value=this.backgroundTexture),Object.prototype.hasOwnProperty.call(t.uniforms,"useBackgroundTexture")&&(t.uniforms.useBackgroundTexture.value=!!this.backgroundTexture),this.applyGlassModeState(t),t.needsUpdate=!0)}applyBackgroundTextureToAllSkins(){this.skins.forEach(t=>this.applyBackgroundTextureToMaterial(t)),this.mesh&&this.applyBackgroundTextureToMaterial(this.mesh.material)}setBackgroundTexture(t){this.backgroundTexture=t,this.applyBackgroundTextureToAllSkins(),this.updateLightIntensityUniforms()}setGlassMode(t){this.glassModeEnabled!==t&&(this.glassModeEnabled=t,this.applyGlassModeStateToAllMaterials())}applyGlassModeState(t){t&&(this.glassModeEnabled?(t.stencilWrite=!0,t.stencilRef=1,t.stencilFunc=vo,t.stencilFuncMask=255,t.stencilWriteMask=255,t.stencilFail=vn,t.stencilZFail=vn,t.stencilZPass=_l,t.depthWrite=!0):(t.stencilWrite=!1,t.stencilRef=0,t.stencilFunc=vo,t.stencilFuncMask=255,t.stencilWriteMask=255,t.stencilFail=vn,t.stencilZFail=vn,t.stencilZPass=_l,t.depthWrite=!t.transparent),t.needsUpdate=!0)}applyGlassModeStateToAllMaterials(){this.skins.forEach(t=>this.applyGlassModeState(t)),this.mesh&&this.applyGlassModeState(this.mesh.material)}startAnimation(){let t=Ri(),e=i=>{if(this.disposed||(this.animationFrameId=requestAnimationFrame(e),!t(i)))return;let n=performance.now(),s=this.lastFrameTime===0?1:Math.min((n-this.lastFrameTime)/(1e3/60),3);this.lastFrameTime=n;let r=this.transitionSpeed*s;this.isListening?this.listeningTransition=Math.min(1,this.listeningTransition+r):this.listeningTransition=Math.max(0,this.listeningTransition-r),this.isThinking?this.thinkingTransition=Math.min(1,this.thinkingTransition+r):this.thinkingTransition=Math.max(0,this.thinkingTransition-r);let o=this.mesh.position.x,a=this.mesh.position.y,l=o-this.prevMeshX,c=a-this.prevMeshY,h=Math.min(1,.15*s);this.smoothVelocityX+=(l-this.smoothVelocityX)*h,this.smoothVelocityY+=(c-this.smoothVelocityY)*h,this.liquidPhysics.velocityX=this.smoothVelocityX,this.liquidPhysics.velocityY=this.smoothVelocityY,this.prevMeshX=o,this.prevMeshY=a;let d=this.options.audio.getAnalyser();if(d){let g=this.options.audio.getFrequencyData(),y=this.isThinking?(Date.now()-this.thinkingStartTime)/this.thinkingDuration:0,m=this.displacement,p;if(m?.active){let{frame:_,audioActive:T}=mh(this.mesh,g,d,this.spikes.x,this.spikes.y,this.spikes.z,this.amplitude.x,this.amplitude.y,this.amplitude.z,this.time.x,this.time.y,this.time.z,this.baseScale,this.touchPoints,this.listeningTransition,this.thinkingTransition,y,this.audioEffects,this.liquidPhysics);m.submit(_),p=T}else p=Bf(this.mesh,g,d,this.spikes.x,this.spikes.y,this.spikes.z,this.amplitude.x,this.amplitude.y,this.amplitude.z,this.time.x,this.time.y,this.time.z,this.baseScale,this.touchPoints,this.listeningTransition,this.thinkingTransition,y,this.audioEffects,this.liquidPhysics);let x=this.audioEffects.rotateWhilePlaying??!0,E=(p&&!x?0:p?.4:1)*s;this.mesh.rotation.x+=this.rotation.x*E,this.mesh.rotation.y+=this.rotation.y*E,this.mesh.rotation.z+=this.rotation.z*E}else this.mesh.rotation.x+=this.rotation.x*s,this.mesh.rotation.y+=this.rotation.y*s,this.mesh.rotation.z+=this.rotation.z*s;if(this.cursorFollowEnabled){let g=Math.sin(performance.now()*25e-5)*.08,y=Math.cos(performance.now()*2e-4)*.04,m=this.cursorFollowSensitivity,p=this.hasPointerInput?Math.PI/2+this.pointerTarget.y*1.1*m:Math.PI/2+g,x=this.hasPointerInput?this.pointerTarget.x*.55*m:y,E=Math.min(1,.08*s);this.mesh.rotation.y+=(p-this.mesh.rotation.y)*E,this.mesh.rotation.x+=(x-this.mesh.rotation.x)*E}let u=Date.now();this.touchPoints=this.touchPoints.filter(g=>u-g.startTime<g.duration);let f=this.mesh.material;f.uniforms?.uTime&&(f.uniforms.uTime.value=performance.now()*.001),this.options.renderer.render(this.options.scene,this.options.camera),this.options.onAfterRender?.()};e()}stopAnimation(){this.animationFrameId!==null&&(cancelAnimationFrame(this.animationFrameId),this.animationFrameId=null),this.lastFrameTime=0}getMesh(){return this.mesh}setSkin(t){let e=this.skins.get(t);if(e){let i=this.mesh.material,n=i.uniforms?.shininess?.value||50,s=i.wireframe;this.currentSkin=t,this.mesh.material=e,this.applyBackgroundTextureToMaterial(e),e.uniforms?.opacity&&(e.uniforms.opacity.value=this.opacity),this.updateMaterialOpacity(this.opacity),this.setColor("x",this.colors.x),this.setColor("y",this.colors.y),this.setColor("z",this.colors.z),e.uniforms.shininess&&(e.uniforms.shininess.value=n),e.wireframe=s,this.updateLightIntensityUniforms()}}getCurrentSkin(){return this.currentSkin}getCurrentSkinType(){return this.currentSkin}getSpikes(){return{...this.spikes}}setSpikes(t,e,i){this.spikes={x:t,y:e,z:i}}getAmplitude(){return{...this.amplitude}}isClickInteractionEnabled(){return this.clickEnabled}setAmplitude(t,e,i){this.amplitude={x:t,y:e,z:i}}getTime(){return{...this.time}}setTime(t,e,i){this.time={x:t,y:e,z:i}}getRotation(){return{...this.rotation}}setRotation(t,e,i){this.rotation={x:t,y:e,z:i}}setCursorFollowEnabled(t){this.cursorFollowEnabled=t,t?this.bindPointerTracking():(this.unbindPointerTracking(),this.hasPointerInput=!1)}getCursorFollowEnabled(){return this.cursorFollowEnabled}setCursorFollowSensitivity(t){this.cursorFollowSensitivity=Math.max(.1,Math.min(2.5,t))}getCursorFollowSensitivity(){return this.cursorFollowSensitivity}getColors(){return{...this.colors}}setColors(t,e,i){this.setColor("x",t),this.setColor("y",e),this.setColor("z",i)}setColor(t,e){this.colors[t]=e;let i={x:"_color1",y:"_color2",z:"_color3"};this.skins.forEach(n=>{let s=n,r=i[t];s?.uniforms?.[r]&&(s.uniforms[r].value=new L(e))}),this.updateLightColors()}getOpacity(){return this.opacity}setOpacity(t){let e=Math.max(0,Math.min(1,t));this.opacity=e,this.updateMaterialOpacity(e)}updateMaterialOpacity(t){let e=t<.999;if(this.skins.forEach(i=>{let n=i;n.uniforms?.opacity&&(n.uniforms.opacity.value=t),n.transparent=e,n.depthWrite=!e,n.opacity=t,n.needsUpdate=!0}),this.mesh){let i=this.mesh.material;i.uniforms?.opacity&&(i.uniforms.opacity.value=t),i.transparent=e,i.depthWrite=!e,i.opacity=t,i.needsUpdate=!0}}isDisplacementOffMainThread(){return this.displacement?.active??!1}setResolution(t){let e=dh(t);this.mesh.geometry.dispose(),this.mesh.geometry=e}getScale(){return this.baseScale}setScale(t){rt.info("BlobXyz.setScale called with:",t),this.baseScale=t,rt.info("Base scale set to:",this.baseScale)}getWireframe(){return this.mesh.material.wireframe}setWireframe(t){this.mesh.material.wireframe=t}getShininess(){return this.mesh.material.uniforms.shininess?.value||0}setShininess(t){let e=this.mesh.material;e.uniforms.shininess&&(e.uniforms.shininess.value=t)}setLightIntensity(t){this.lightIntensity=t,t>0?(this.lights||this.initializeLights(),this.lights&&(this.lights.x.intensity=t,this.lights.y.intensity=t,this.lights.z.intensity=t)):this.lights&&(this.lights.x.intensity=0,this.lights.y.intensity=0,this.lights.z.intensity=0),this.updateLightIntensityUniforms()}setLightPosition(t,e,i){let n=s=>{s.uniforms&&Object.prototype.hasOwnProperty.call(s.uniforms,"lightPosition")&&(s.uniforms.lightPosition.value.x=t,s.uniforms.lightPosition.value.y=e,s.uniforms.lightPosition.value.z=i,s.needsUpdate=!0)};this.skins.forEach(n),this.mesh&&n(this.mesh.material)}getLightPosition(){let t=this.mesh.material;if(t.uniforms.lightPosition){let e=t.uniforms.lightPosition.value;return{x:e.x,y:e.y,z:e.z}}return{x:1e3,y:2500,z:200}}setTouchStrength(t){this.touchStrength=t}getTouchStrength(){return this.touchStrength}setTouchDuration(t){this.touchDuration=t}getTouchDuration(){return this.touchDuration}setMaxTouchPoints(t){this.maxTouchPoints=t}getMaxTouchPoints(){return this.maxTouchPoints}setTransitionSpeed(t){this.transitionSpeed=t}getTransitionSpeed(){return this.transitionSpeed}setThinkingDuration(t){this.thinkingDuration=t}getThinkingDuration(){return this.thinkingDuration}setClickCallback(t){this.onClick=t}triggerPulse(){this.touchPoints.length>=this.maxTouchPoints&&this.touchPoints.shift(),this.touchPoints.push({position:this.mesh.position.clone(),strength:this.touchStrength,startTime:Date.now(),duration:this.touchDuration})}setRightClickCallback(t){this.onRightClick=t}setDoubleRightClickCallback(t){this.onDoubleRightClick=t}initializeLights(){let t=new bs(new L(this.colors.x).getHex(),this.lightIntensity,10),e=new bs(new L(this.colors.y).getHex(),this.lightIntensity,10),i=new bs(new L(this.colors.z).getHex(),this.lightIntensity,10);t.position.set(3,0,0),e.position.set(0,3,0),i.position.set(0,0,3),this.options.scene.add(t),this.options.scene.add(e),this.options.scene.add(i),this.lights={x:t,y:e,z:i}}updateLightColors(){this.lights&&(this.lights.x.color.setHex(new L(this.colors.x).getHex()),this.lights.y.color.setHex(new L(this.colors.y).getHex()),this.lights.z.color.setHex(new L(this.colors.z).getHex()))}updateLightIntensityUniforms(){let t=e=>{e.uniforms&&Object.prototype.hasOwnProperty.call(e.uniforms,"lightIntensity")&&(e.uniforms.lightIntensity.value=this.lightIntensity,e.needsUpdate=!0)};this.skins.forEach(t),this.mesh&&t(this.mesh.material)}bindPointerTracking(){if(this.pointerCleanup||typeof window>"u")return;let t=i=>{let n=i.clientX/window.innerWidth*2-1,s=i.clientY/window.innerHeight*2-1;this.pointerTarget.x=Math.max(-1,Math.min(1,s)),this.pointerTarget.y=Math.max(-1,Math.min(1,n)),this.hasPointerInput=!0},e=()=>{this.hasPointerInput=!1};window.addEventListener("pointermove",t,{passive:!0}),window.addEventListener("pointerleave",e,{passive:!0}),this.pointerCleanup=()=>{window.removeEventListener("pointermove",t),window.removeEventListener("pointerleave",e),this.pointerCleanup=null}}unbindPointerTracking(){this.pointerCleanup?.()}setRandomBlob(){this.dna=rm(),this.spikes={x:_i(this.config.spikes.rMin,this.config.spikes.rMax,this.config.spikes.digits),y:_i(this.config.spikes.rMin,this.config.spikes.rMax,this.config.spikes.digits),z:_i(this.config.spikes.rMin,this.config.spikes.rMax,this.config.spikes.digits)},this.amplitude={x:_i(.3,1.2,1),y:_i(.3,1.2,1),z:_i(.3,1.2,1)},this.time={x:_i(.5,10,1),y:_i(.5,10,1),z:_i(.5,10,1)},yr()?this.rotation={x:_i(0,.01,3),y:_i(0,.01,3),z:_i(0,.01,3)}:this.rotation={x:0,y:0,z:0};let t=_i(this.config.resolution.min,this.config.resolution.max);this.setResolution(t),this.setColors(mt(),mt(),mt()),this.setShininess(_i(1,200,1)),this.setWireframe(yr(.1))}exportGLTF(){new ts().parse(this.options.scene,t=>{let e=new globalThis.Blob([t],{type:"model/gltf-binary"}),i=document.createElement("a");i.href=URL.createObjectURL(e),i.download="kwami-blob.glb",i.click()},t=>{rt.error("Failed to export GLTF:",t)},{binary:!0})}enableClickInteraction(){if(this.clickEnabled)return;this.clickEnabled=!0;let t=this.options.renderer.domElement,e=new Ms,i=new oe,n=!1,s={x:0,y:0},r=async d=>{let u=t.getBoundingClientRect();i.x=(d.clientX-u.left)/u.width*2-1,i.y=-((d.clientY-u.top)/u.height)*2+1,e.setFromCamera(i,this.options.camera);let f=e.intersectObject(this.mesh);if(f.length>0){let g=f[0];if(g.point)if(this.onClick)await this.onClick();else{let y=this.mesh.worldToLocal(g.point.clone());this.touchPoints.length>=this.maxTouchPoints&&this.touchPoints.shift(),this.touchPoints.push({position:y,strength:this.touchStrength,startTime:Date.now(),duration:this.touchDuration})}}},o=async d=>{d.preventDefault();let u=t.getBoundingClientRect();i.x=(d.clientX-u.left)/u.width*2-1,i.y=-((d.clientY-u.top)/u.height)*2+1,e.setFromCamera(i,this.options.camera),e.intersectObject(this.mesh).length>0&&(this.onDoubleClick?await this.onDoubleClick():this.onConversationToggle?await this.onConversationToggle():this.isListening?this.stopListening():await this.startListening())},a=async d=>{d.preventDefault();let u=t.getBoundingClientRect();if(i.x=(d.clientX-u.left)/u.width*2-1,i.y=-((d.clientY-u.top)/u.height)*2+1,e.setFromCamera(i,this.options.camera),e.intersectObject(this.mesh).length>0){let f=Date.now(),g=300;f-this.lastRightClickTime<g?(this.rightClickTimeout&&(clearTimeout(this.rightClickTimeout),this.rightClickTimeout=null),this.onDoubleRightClick&&await this.onDoubleRightClick()):this.rightClickTimeout=window.setTimeout(async()=>{this.onRightClick&&await this.onRightClick(),this.rightClickTimeout=null},g),this.lastRightClickTime=f}},l=d=>{d.button!==2&&(n=!0,s={x:d.clientX,y:d.clientY})},c=d=>{if(!n)return;let u=d.clientX-s.x,f=d.clientY-s.y;this.mesh.rotation.y+=u*.01,this.mesh.rotation.x+=f*.01;let g=(Math.abs(u)>Math.abs(f)?u:-f)*.005;this.mesh.rotation.z+=g,s={x:d.clientX,y:d.clientY}},h=()=>{n=!1};t.addEventListener("click",r),t.addEventListener("dblclick",o),t.addEventListener("contextmenu",a),t.addEventListener("mousedown",l),t.addEventListener("mousemove",c),t.addEventListener("mouseup",h),t.addEventListener("mouseleave",h),this._clickHandler=r,this._dblClickHandler=o,this._contextMenuHandler=a,this._mouseDownHandler=l,this._mouseMoveHandler=c,this._mouseUpHandler=h}disableClickInteraction(){if(!this.clickEnabled)return;this.clickEnabled=!1;let t=this.options.renderer.domElement,e=this;e._clickHandler&&(t.removeEventListener("click",e._clickHandler),delete e._clickHandler),e._dblClickHandler&&(t.removeEventListener("dblclick",e._dblClickHandler),delete e._dblClickHandler),e._contextMenuHandler&&(t.removeEventListener("contextmenu",e._contextMenuHandler),delete e._contextMenuHandler),e._mouseDownHandler&&(t.removeEventListener("mousedown",e._mouseDownHandler),delete e._mouseDownHandler),e._mouseMoveHandler&&(t.removeEventListener("mousemove",e._mouseMoveHandler),delete e._mouseMoveHandler),e._mouseUpHandler&&(t.removeEventListener("mouseup",e._mouseUpHandler),t.removeEventListener("mouseleave",e._mouseUpHandler),delete e._mouseUpHandler),this.rightClickTimeout&&(clearTimeout(this.rightClickTimeout),this.rightClickTimeout=null),this.isListening&&this.stopListening(),this.touchPoints=[]}async startListening(){try{await this.options.audio.startMicrophoneListening(),this.isListening=!0,rt.debug("Started listening to microphone")}catch(t){throw rt.error("Failed to start listening:",t),t}}stopListening(){this.options.audio.stopMicrophoneListening(),this.isListening=!1,rt.info("\u{1F507} Stopped listening to microphone")}startThinking(){this.thinkingTimeout!==null&&clearTimeout(this.thinkingTimeout),this.isThinking=!0,this.thinkingStartTime=Date.now(),rt.info(`\u{1F914} Started thinking mode (${this.thinkingDuration/1e3}s)`),this.thinkingTimeout=window.setTimeout(()=>{this.stopThinking()},this.thinkingDuration)}stopThinking(){this.thinkingTimeout!==null&&(clearTimeout(this.thinkingTimeout),this.thinkingTimeout=null),this.isThinking=!1,rt.info("\u{1F4AD} Stopped thinking mode")}dispose(){this.disposed||(this.disposed=!0,this.unbindPointerTracking(),this.disableClickInteraction(),this.stopThinking(),this.stopAnimation(),this.displacement?.dispose(),this.displacement=null,this.position.dispose(),this.options.scene.remove(this.mesh),this.mesh.geometry.dispose(),this.skins.forEach(t=>t.dispose()),this.skins.clear(),this.backgroundTexture&&(this.backgroundTexture.dispose(),this.backgroundTexture=null),this.lights&&(this.options.scene.remove(this.lights.x),this.options.scene.remove(this.lights.y),this.options.scene.remove(this.lights.z),this.lights=null))}};var Il={classic:{colors:{hot:"#ffffff",mid1:"#ff7733",mid2:"#ff4477",mid3:"#7744ff",outer:"#4477ff"}},fire:{colors:{hot:"#ffffff",mid1:"#ffcc00",mid2:"#ff6600",mid3:"#ff3300",outer:"#990000"},effects:{bloomIntensity:1}},ice:{colors:{hot:"#ffffff",mid1:"#aaffff",mid2:"#66ccff",mid3:"#3399ff",outer:"#0066cc"},effects:{bloomIntensity:.9}},nebula:{colors:{hot:"#ffccff",mid1:"#ff66ff",mid2:"#cc33ff",mid3:"#6633cc",outer:"#330066"},effects:{bloomIntensity:1,chromaticAberration:.008}},void:{colors:{hot:"#666666",mid1:"#444444",mid2:"#333333",mid3:"#222222",outer:"#111111"},effects:{bloomIntensity:.4,lensingStrength:.18}}};function FS(){return{scheme:"classic"}}function zS(){return{radius:1.3,blackHoleRadius:1.3,eventHorizonRadius:1.3*1.05,glowIntensity:1,pulseSpeed:2.5}}function OS(){return{innerRadius:.2,outerRadius:8,tiltAngle:Math.PI/3,flowSpeed:.22,noiseScale:2.5,density:1.3}}function BS(){return Il.classic.colors}function HS(){return{count:2e4,fieldRadius:2e3,twinkleSpeed:2.5}}function VS(){return{autoRotate:!1,autoRotateSpeed:.1,diskRotationSpeed:.005,starsRotationSpeed:.003}}function GS(){return{bloomIntensity:.8,bloomThreshold:.8,bloomRadius:.7,lensingStrength:.12,lensingRadius:.3,chromaticAberration:.005}}function WS(){return{enabled:!0,reactivity:1,bassDiskGlow:.5,midDiskSpeed:.3,highStarTwinkle:.4,smoothing:.8}}function pm(){return{colorScheme:FS(),core:zS(),disk:OS(),colors:BS(),stars:HS(),animation:VS(),effects:GS(),audioEffects:WS(),scale:1}}function Fh(t){return Il[t]?.colors??Il.classic.colors}function zh(t){return Il[t]?.effects??{}}var XS=`
  varying vec2 vUv;
  varying float vRadius;
  varying float vAngle;
  
  void main() {
    vUv = uv;
    vRadius = length(position.xy);
    vAngle = atan(position.y, position.x);
    gl_Position = projectionMatrix * modelViewMatrix * vec4(position, 1.0);
  }
`,qS=`
  uniform float uTime;
  uniform vec3 uColorHot;
  uniform vec3 uColorMid1;
  uniform vec3 uColorMid2;
  uniform vec3 uColorMid3;
  uniform vec3 uColorOuter;
  uniform float uNoiseScale;
  uniform float uFlowSpeed;
  uniform float uDensity;
  uniform float uInnerRadius;
  uniform float uOuterRadius;
  uniform float uAudioBass;
  uniform float uAudioMid;

  varying vec2 vUv;
  varying float vRadius;
  varying float vAngle;

  // Simplex noise functions
  vec3 mod289(vec3 x) { return x - floor(x * (1.0 / 289.0)) * 289.0; }
  vec4 mod289(vec4 x) { return x - floor(x * (1.0 / 289.0)) * 289.0; }
  vec4 permute(vec4 x) { return mod289(((x*34.0)+1.0)*x); }
  vec4 taylorInvSqrt(vec4 r) { return 1.79284291400159 - 0.85373472095314 * r; }
  
  float snoise(vec3 v) {
    const vec2 C = vec2(1.0/6.0, 1.0/3.0);
    const vec4 D = vec4(0.0, 0.5, 1.0, 2.0);
    vec3 i = floor(v + dot(v, C.yyy));
    vec3 x0 = v - i + dot(i, C.xxx);
    vec3 g = step(x0.yzx, x0.xyz);
    vec3 l = 1.0 - g;
    vec3 i1 = min(g.xyz, l.zxy);
    vec3 i2 = max(g.xyz, l.zxy);
    vec3 x1 = x0 - i1 + C.xxx;
    vec3 x2 = x0 - i2 + C.yyy;
    vec3 x3 = x0 - D.yyy;
    i = mod289(i);
    vec4 p = permute(permute(permute(
              i.z + vec4(0.0, i1.z, i2.z, 1.0))
            + i.y + vec4(0.0, i1.y, i2.y, 1.0))
            + i.x + vec4(0.0, i1.x, i2.x, 1.0));
    float n_ = 0.142857142857;
    vec3 ns = n_ * D.wyz - D.xzx;
    vec4 j = p - 49.0 * floor(p * ns.z * ns.z);
    vec4 x_ = floor(j * ns.z);
    vec4 y_ = floor(j - 7.0 * x_);
    vec4 x = x_ * ns.x + ns.yyyy;
    vec4 y = y_ * ns.x + ns.yyyy;
    vec4 h = 1.0 - abs(x) - abs(y);
    vec4 b0 = vec4(x.xy, y.xy);
    vec4 b1 = vec4(x.zw, y.zw);
    vec4 s0 = floor(b0) * 2.0 + 1.0;
    vec4 s1 = floor(b1) * 2.0 + 1.0;
    vec4 sh = -step(h, vec4(0.0));
    vec4 a0 = b0.xzyw + s0.xzyw * sh.xxyy;
    vec4 a1 = b1.xzyw + s1.xzyw * sh.zzww;
    vec3 p0 = vec3(a0.xy, h.x);
    vec3 p1 = vec3(a0.zw, h.y);
    vec3 p2 = vec3(a1.xy, h.z);
    vec3 p3 = vec3(a1.zw, h.w);
    vec4 norm = taylorInvSqrt(vec4(dot(p0,p0), dot(p1,p1), dot(p2,p2), dot(p3,p3)));
    p0 *= norm.x; p1 *= norm.y; p2 *= norm.z; p3 *= norm.w;
    vec4 m = max(0.6 - vec4(dot(x0,x0), dot(x1,x1), dot(x2,x2), dot(x3,x3)), 0.0);
    m = m * m;
    return 42.0 * dot(m*m, vec4(dot(p0,x0), dot(p1,x1), dot(p2,x2), dot(p3,x3)));
  }

  void main() {
    float normalizedRadius = smoothstep(uInnerRadius, uOuterRadius, vRadius);
    
    // Spiral pattern with audio influence on speed
    float audioSpeedMod = 1.0 + uAudioMid * 0.5;
    float spiral = vAngle * 3.0 - (1.0 / (normalizedRadius + 0.1)) * 2.0;
    vec2 noiseUv = vec2(
      vUv.x + uTime * uFlowSpeed * audioSpeedMod * (2.0 / (vRadius * 0.3 + 1.0)) + sin(spiral) * 0.1,
      vUv.y * 0.8 + cos(spiral) * 0.1
    );
    
    // Multi-octave noise
    float noiseVal1 = snoise(vec3(noiseUv * uNoiseScale, uTime * 0.15));
    float noiseVal2 = snoise(vec3(noiseUv * uNoiseScale * 3.0 + 0.8, uTime * 0.22));
    float noiseVal3 = snoise(vec3(noiseUv * uNoiseScale * 6.0 + 1.5, uTime * 0.3));
    
    float noiseVal = (noiseVal1 * 0.45 + noiseVal2 * 0.35 + noiseVal3 * 0.2);
    noiseVal = (noiseVal + 1.0) * 0.5;
    
    // Color gradient based on radius
    vec3 color = uColorOuter;
    color = mix(color, uColorMid3, smoothstep(0.0, 0.25, normalizedRadius));
    color = mix(color, uColorMid2, smoothstep(0.2, 0.55, normalizedRadius));
    color = mix(color, uColorMid1, smoothstep(0.5, 0.75, normalizedRadius));
    color = mix(color, uColorHot, smoothstep(0.7, 0.95, normalizedRadius));
    
    color *= (0.5 + noiseVal * 1.0);
    
    // Brightness with audio bass influence
    float audioGlow = 1.0 + uAudioBass * 0.8;
    float brightness = pow(1.0 - normalizedRadius, 1.0) * 3.5 * audioGlow + 0.5;
    brightness *= (0.3 + noiseVal * 2.2);
    
    // Pulse animation
    float pulse = sin(uTime * 1.8 + normalizedRadius * 12.0 + vAngle * 2.0) * 0.15 + 0.85;
    brightness *= pulse;
    
    // Alpha with density
    float alpha = uDensity * (0.2 + noiseVal * 0.9);
    alpha *= smoothstep(0.0, 0.15, normalizedRadius);
    alpha *= (1.0 - smoothstep(0.85, 1.0, normalizedRadius));
    alpha = clamp(alpha, 0.0, 1.0);

    gl_FragColor = vec4(color * brightness, alpha);
  }
`,YS=`
  uniform float uTime;
  uniform float uPixelRatio;
  uniform float uTwinkleSpeed;
  uniform float uAudioHigh;
  
  attribute float size;
  attribute float twinkle;
  
  varying vec3 vColor;
  varying float vTwinkle;
  
  void main() {
    vColor = color;
    float audioTwinkle = 1.0 + uAudioHigh * 0.5;
    vTwinkle = sin(uTime * uTwinkleSpeed * audioTwinkle + twinkle) * 0.5 + 0.5;
    
    vec4 mvPosition = modelViewMatrix * vec4(position, 1.0);
    gl_PointSize = size * uPixelRatio * (300.0 / -mvPosition.z);
    gl_Position = projectionMatrix * mvPosition;
  }
`,ZS=`
  varying vec3 vColor;
  varying float vTwinkle;
  
  void main() {
    float dist = distance(gl_PointCoord, vec2(0.5));
    if (dist > 0.5) discard;
    
    float alpha = 1.0 - smoothstep(0.0, 0.5, dist);
    alpha *= (0.2 + vTwinkle * 0.8);
    
    gl_FragColor = vec4(vColor, alpha);
  }
`,jS=`
  varying vec3 vNormal;
  varying vec3 vPosition;
  
  void main() {
    vNormal = normalize(normalMatrix * normal);
    vPosition = position;
    gl_Position = projectionMatrix * modelViewMatrix * vec4(position, 1.0);
  }
`,KS=`
  uniform float uTime;
  uniform vec3 uCameraPosition;
  uniform float uGlowIntensity;
  uniform float uPulseSpeed;
  uniform float uAudioBass;
  
  varying vec3 vNormal;
  varying vec3 vPosition;
  
  void main() {
    vec3 viewDirection = normalize(uCameraPosition - vPosition);
    float fresnel = 1.0 - abs(dot(vNormal, viewDirection));
    fresnel = pow(fresnel, 2.5);
    
    vec3 glowColor = vec3(1.0, 0.4, 0.1);
    float audioGlow = 1.0 + uAudioBass * 0.5;
    float pulse = sin(uTime * uPulseSpeed) * 0.15 + 0.85;
    
    gl_FragColor = vec4(glowColor * fresnel * pulse * uGlowIntensity * audioGlow, fresnel * 0.4);
  }
`,mm={uniforms:{tDiffuse:{value:null},blackHoleScreenPos:{value:new oe(.5,.5)},lensingStrength:{value:.12},lensingRadius:{value:.3},aspectRatio:{value:1},chromaticAberration:{value:.005}},vertexShader:`
    varying vec2 vUv;
    void main() {
      vUv = uv;
      gl_Position = projectionMatrix * modelViewMatrix * vec4(position, 1.0);
    }
  `,fragmentShader:`
    uniform sampler2D tDiffuse;
    uniform vec2 blackHoleScreenPos;
    uniform float lensingStrength;
    uniform float lensingRadius;
    uniform float aspectRatio;
    uniform float chromaticAberration;
    
    varying vec2 vUv;
    
    void main() {
      vec2 screenPos = vUv;
      vec2 toCenter = screenPos - blackHoleScreenPos;
      toCenter.x *= aspectRatio;
      float dist = length(toCenter);
      
      float distortionAmount = lensingStrength / (dist * dist + 0.003);
      distortionAmount = clamp(distortionAmount, 0.0, 0.7);
      float falloff = smoothstep(lensingRadius, lensingRadius * 0.3, dist);
      distortionAmount *= falloff;
      
      vec2 offset = normalize(toCenter) * distortionAmount;
      offset.x /= aspectRatio;
      
      vec2 distortedUvR = screenPos - offset * (1.0 + chromaticAberration);
      vec2 distortedUvG = screenPos - offset;
      vec2 distortedUvB = screenPos - offset * (1.0 - chromaticAberration);
      
      float r = texture2D(tDiffuse, distortedUvR).r;
      float g = texture2D(tDiffuse, distortedUvG).g;
      float b = texture2D(tDiffuse, distortedUvB).b;
      
      gl_FragColor = vec4(r, g, b, 1.0);
    }
  `};function gm(t,e,i,n,s,r){return{uTime:{value:0},uColorHot:{value:new L(i.hot)},uColorMid1:{value:new L(i.mid1)},uColorMid2:{value:new L(i.mid2)},uColorMid3:{value:new L(i.mid3)},uColorOuter:{value:new L(i.outer)},uNoiseScale:{value:s},uFlowSpeed:{value:n},uDensity:{value:r},uInnerRadius:{value:t},uOuterRadius:{value:e},uAudioBass:{value:0},uAudioMid:{value:0}}}function vm(t){return new ve({uniforms:t,vertexShader:XS,fragmentShader:qS,transparent:!0,side:jt,depthWrite:!1,blending:zt})}function ym(t,e){return{uTime:{value:0},uPixelRatio:{value:t},uTwinkleSpeed:{value:e},uAudioHigh:{value:0}}}function xm(t){return new ve({uniforms:t,vertexShader:YS,fragmentShader:ZS,transparent:!0,vertexColors:!0,blending:zt,depthWrite:!1})}function _m(t,e,i){return{uTime:{value:0},uCameraPosition:{value:i.clone()},uGlowIntensity:{value:t},uPulseSpeed:{value:e},uAudioBass:{value:0}}}function bm(t){return new ve({uniforms:t,vertexShader:jS,fragmentShader:KS,transparent:!0,blending:zt,side:ei})}function Oh(t,e){t.uColorHot.value.set(e.hot),t.uColorMid1.value.set(e.mid1),t.uColorMid2.value.set(e.mid2),t.uColorMid3.value.set(e.mid3),t.uColorOuter.value.set(e.outer)}var xr={name:"CopyShader",uniforms:{tDiffuse:{value:null},opacity:{value:1}},vertexShader:`

		varying vec2 vUv;

		void main() {

			vUv = uv;
			gl_Position = projectionMatrix * modelViewMatrix * vec4( position, 1.0 );

		}`,fragmentShader:`

		uniform float opacity;

		uniform sampler2D tDiffuse;

		varying vec2 vUv;

		void main() {

			vec4 texel = texture2D( tDiffuse, vUv );
			gl_FragColor = opacity * texel;


		}`};var zi=class{constructor(){this.isPass=!0,this.enabled=!0,this.needsSwap=!0,this.clear=!1,this.renderToScreen=!1}setSize(){}render(){console.error("THREE.Pass: .render() must be implemented in derived pass.")}dispose(){}},$S=new Ss(-1,1,1,-1,0,1),Bh=class extends ft{constructor(){super(),this.setAttribute("position",new Ke([-1,3,0,-1,-1,0,3,-1,0],3)),this.setAttribute("uv",new Ke([0,2,0,0,2,0],2))}},JS=new Bh,is=class{constructor(e){this._mesh=new qe(JS,e)}dispose(){this._mesh.geometry.dispose()}render(e){e.render(this._mesh,$S)}get material(){return this._mesh.material}set material(e){this._mesh.material=e}};var ns=class extends zi{constructor(e,i="tDiffuse"){super(),this.textureID=i,this.uniforms=null,this.material=null,e instanceof ve?(this.uniforms=e.uniforms,this.material=e):e&&(this.uniforms=Rn.clone(e.uniforms),this.material=new ve({name:e.name!==void 0?e.name:"unspecified",defines:Object.assign({},e.defines),uniforms:this.uniforms,vertexShader:e.vertexShader,fragmentShader:e.fragmentShader})),this._fsQuad=new is(this.material)}render(e,i,n){this.uniforms[this.textureID]&&(this.uniforms[this.textureID].value=n.texture),this._fsQuad.material=this.material,this.renderToScreen?(e.setRenderTarget(null),this._fsQuad.render(e)):(e.setRenderTarget(i),this.clear&&e.clear(e.autoClearColor,e.autoClearDepth,e.autoClearStencil),this._fsQuad.render(e))}dispose(){this.material.dispose(),this._fsQuad.dispose()}};var So=class extends zi{constructor(e,i){super(),this.scene=e,this.camera=i,this.clear=!0,this.needsSwap=!1,this.inverse=!1}render(e,i,n){let s=e.getContext(),r=e.state;r.buffers.color.setMask(!1),r.buffers.depth.setMask(!1),r.buffers.color.setLocked(!0),r.buffers.depth.setLocked(!0);let o,a;this.inverse?(o=0,a=1):(o=1,a=0),r.buffers.stencil.setTest(!0),r.buffers.stencil.setOp(s.REPLACE,s.REPLACE,s.REPLACE),r.buffers.stencil.setFunc(s.ALWAYS,o,4294967295),r.buffers.stencil.setClear(a),r.buffers.stencil.setLocked(!0),e.setRenderTarget(n),this.clear&&e.clear(),e.render(this.scene,this.camera),e.setRenderTarget(i),this.clear&&e.clear(),e.render(this.scene,this.camera),r.buffers.color.setLocked(!1),r.buffers.depth.setLocked(!1),r.buffers.color.setMask(!0),r.buffers.depth.setMask(!0),r.buffers.stencil.setLocked(!1),r.buffers.stencil.setFunc(s.EQUAL,1,4294967295),r.buffers.stencil.setOp(s.KEEP,s.KEEP,s.KEEP),r.buffers.stencil.setLocked(!0)}},Dl=class extends zi{constructor(){super(),this.needsSwap=!1}render(e){e.state.buffers.stencil.setLocked(!1),e.state.buffers.stencil.setTest(!1)}};var _r=class{constructor(e,i){if(this.renderer=e,this._pixelRatio=e.getPixelRatio(),i===void 0){let n=e.getSize(new oe);this._width=n.width,this._height=n.height,i=new Rt(this._width*this._pixelRatio,this._height*this._pixelRatio,{type:Ot}),i.texture.name="EffectComposer.rt1"}else this._width=i.width,this._height=i.height;this.renderTarget1=i,this.renderTarget2=i.clone(),this.renderTarget2.texture.name="EffectComposer.rt2",this.writeBuffer=this.renderTarget1,this.readBuffer=this.renderTarget2,this.renderToScreen=!0,this.passes=[],this.copyPass=new ns(xr),this.copyPass.material.blending=Tn,this.timer=new eo}swapBuffers(){let e=this.readBuffer;this.readBuffer=this.writeBuffer,this.writeBuffer=e}addPass(e){this.passes.push(e),e.setSize(this._width*this._pixelRatio,this._height*this._pixelRatio)}insertPass(e,i){this.passes.splice(i,0,e),e.setSize(this._width*this._pixelRatio,this._height*this._pixelRatio)}removePass(e){let i=this.passes.indexOf(e);i!==-1&&this.passes.splice(i,1)}isLastEnabledPass(e){for(let i=e+1;i<this.passes.length;i++)if(this.passes[i].enabled)return!1;return!0}render(e){this.timer.update(),e===void 0&&(e=this.timer.getDelta());let i=this.renderer.getRenderTarget(),n=!1;for(let s=0,r=this.passes.length;s<r;s++){let o=this.passes[s];if(o.enabled!==!1){if(o.renderToScreen=this.renderToScreen&&this.isLastEnabledPass(s),o.render(this.renderer,this.writeBuffer,this.readBuffer,e,n),o.needsSwap){if(n){let a=this.renderer.getContext(),l=this.renderer.state.buffers.stencil;l.setFunc(a.NOTEQUAL,1,4294967295),this.copyPass.render(this.renderer,this.writeBuffer,this.readBuffer,e),l.setFunc(a.EQUAL,1,4294967295)}this.swapBuffers()}So!==void 0&&(o instanceof So?n=!0:o instanceof Dl&&(n=!1))}}this.renderer.setRenderTarget(i)}reset(e){if(e===void 0){let i=this.renderer.getSize(new oe);this._pixelRatio=this.renderer.getPixelRatio(),this._width=i.width,this._height=i.height,e=this.renderTarget1.clone(),e.setSize(this._width*this._pixelRatio,this._height*this._pixelRatio)}this.renderTarget1.dispose(),this.renderTarget2.dispose(),this.renderTarget1=e,this.renderTarget2=e.clone(),this.writeBuffer=this.renderTarget1,this.readBuffer=this.renderTarget2}setSize(e,i){this._width=e,this._height=i;let n=this._width*this._pixelRatio,s=this._height*this._pixelRatio;this.renderTarget1.setSize(n,s),this.renderTarget2.setSize(n,s);for(let r=0;r<this.passes.length;r++)this.passes[r].setSize(n,s)}setPixelRatio(e){this._pixelRatio=e,this.setSize(this._width,this._height)}dispose(){this.renderTarget1.dispose(),this.renderTarget2.dispose(),this.copyPass.dispose()}};var br=class extends zi{constructor(e,i,n=null,s=null,r=null){super(),this.scene=e,this.camera=i,this.overrideMaterial=n,this.clearColor=s,this.clearAlpha=r,this.clear=!0,this.clearDepth=!1,this.needsSwap=!1,this.isRenderPass=!0,this._oldClearColor=new L}render(e,i,n){let s=e.autoClear;e.autoClear=!1;let r,o;this.overrideMaterial!==null&&(o=this.scene.overrideMaterial,this.scene.overrideMaterial=this.overrideMaterial),this.clearColor!==null&&(e.getClearColor(this._oldClearColor),e.setClearColor(this.clearColor,e.getClearAlpha())),this.clearAlpha!==null&&(r=e.getClearAlpha(),e.setClearAlpha(this.clearAlpha)),this.clearDepth==!0&&e.clearDepth(),e.setRenderTarget(this.renderToScreen?null:n),this.clear===!0&&e.clear(e.autoClearColor,e.autoClearDepth,e.autoClearStencil),e.render(this.scene,this.camera),this.clearColor!==null&&e.setClearColor(this._oldClearColor),this.clearAlpha!==null&&e.setClearAlpha(r),this.overrideMaterial!==null&&(this.scene.overrideMaterial=o),e.autoClear=s}};var Sm={name:"LuminosityHighPassShader",uniforms:{tDiffuse:{value:null},luminosityThreshold:{value:1},smoothWidth:{value:1},defaultColor:{value:new L(0)},defaultOpacity:{value:0}},vertexShader:`

		varying vec2 vUv;

		void main() {

			vUv = uv;

			gl_Position = projectionMatrix * modelViewMatrix * vec4( position, 1.0 );

		}`,fragmentShader:`

		uniform sampler2D tDiffuse;
		uniform vec3 defaultColor;
		uniform float defaultOpacity;
		uniform float luminosityThreshold;
		uniform float smoothWidth;

		varying vec2 vUv;

		void main() {

			vec4 texel = texture2D( tDiffuse, vUv );

			float v = luminance( texel.xyz );

			vec4 outputColor = vec4( defaultColor.rgb, defaultOpacity );

			float alpha = smoothstep( luminosityThreshold, luminosityThreshold + smoothWidth, v );

			gl_FragColor = mix( outputColor, texel, alpha );

		}`};var ss=class t extends zi{constructor(e,i=1,n,s){super(),this.strength=i,this.radius=n,this.threshold=s,this.resolution=e!==void 0?new oe(e.x,e.y):new oe(256,256),this.clearColor=new L(0,0,0),this.needsSwap=!1,this.renderTargetsHorizontal=[],this.renderTargetsVertical=[],this.nMips=5;let r=Math.round(this.resolution.x/2),o=Math.round(this.resolution.y/2);this.renderTargetBright=new Rt(r,o,{type:Ot,depthBuffer:!1}),this.renderTargetBright.texture.name="UnrealBloomPass.bright",this.renderTargetBright.texture.generateMipmaps=!1;for(let h=0;h<this.nMips;h++){let d=new Rt(r,o,{type:Ot,depthBuffer:!1});d.texture.name="UnrealBloomPass.h"+h,d.texture.generateMipmaps=!1,this.renderTargetsHorizontal.push(d);let u=new Rt(r,o,{type:Ot,depthBuffer:!1});u.texture.name="UnrealBloomPass.v"+h,u.texture.generateMipmaps=!1,this.renderTargetsVertical.push(u),r=Math.round(r/2),o=Math.round(o/2)}let a=Sm;this.highPassUniforms=Rn.clone(a.uniforms),this.highPassUniforms.luminosityThreshold.value=s,this.highPassUniforms.smoothWidth.value=.01,this.materialHighPassFilter=new ve({uniforms:this.highPassUniforms,vertexShader:a.vertexShader,fragmentShader:a.fragmentShader}),this.separableBlurMaterials=[];let l=[6,10,14,18,22];r=Math.round(this.resolution.x/2),o=Math.round(this.resolution.y/2);for(let h=0;h<this.nMips;h++)this.separableBlurMaterials.push(this._getSeparableBlurMaterial(l[h])),this.separableBlurMaterials[h].uniforms.invSize.value=new oe(1/r,1/o),r=Math.round(r/2),o=Math.round(o/2);this.compositeMaterial=this._getCompositeMaterial(this.nMips),this.compositeMaterial.uniforms.blurTexture1.value=this.renderTargetsVertical[0].texture,this.compositeMaterial.uniforms.blurTexture2.value=this.renderTargetsVertical[1].texture,this.compositeMaterial.uniforms.blurTexture3.value=this.renderTargetsVertical[2].texture,this.compositeMaterial.uniforms.blurTexture4.value=this.renderTargetsVertical[3].texture,this.compositeMaterial.uniforms.blurTexture5.value=this.renderTargetsVertical[4].texture,this.compositeMaterial.uniforms.bloomStrength.value=i,this.compositeMaterial.uniforms.bloomRadius.value=.1;let c=[1,.8,.6,.4,.2];this.compositeMaterial.uniforms.bloomFactors.value=c,this.bloomTintColors=[new P(1,1,1),new P(1,1,1),new P(1,1,1),new P(1,1,1),new P(1,1,1)],this.compositeMaterial.uniforms.bloomTintColors.value=this.bloomTintColors,this.copyUniforms=Rn.clone(xr.uniforms),this.blendMaterial=new ve({uniforms:this.copyUniforms,vertexShader:xr.vertexShader,fragmentShader:xr.fragmentShader,premultipliedAlpha:!0,blending:zt,depthTest:!1,depthWrite:!1,transparent:!0}),this._oldClearColor=new L,this._oldClearAlpha=1,this._basic=new Wn,this._fsQuad=new is(null)}dispose(){for(let e=0;e<this.renderTargetsHorizontal.length;e++)this.renderTargetsHorizontal[e].dispose();for(let e=0;e<this.renderTargetsVertical.length;e++)this.renderTargetsVertical[e].dispose();this.renderTargetBright.dispose();for(let e=0;e<this.separableBlurMaterials.length;e++)this.separableBlurMaterials[e].dispose();this.compositeMaterial.dispose(),this.blendMaterial.dispose(),this._basic.dispose(),this._fsQuad.dispose()}setSize(e,i){let n=Math.round(e/2),s=Math.round(i/2);this.renderTargetBright.setSize(n,s);for(let r=0;r<this.nMips;r++)this.renderTargetsHorizontal[r].setSize(n,s),this.renderTargetsVertical[r].setSize(n,s),this.separableBlurMaterials[r].uniforms.invSize.value=new oe(1/n,1/s),n=Math.round(n/2),s=Math.round(s/2)}render(e,i,n,s,r){e.getClearColor(this._oldClearColor),this._oldClearAlpha=e.getClearAlpha();let o=e.autoClear;e.autoClear=!1,e.setClearColor(this.clearColor,0),r&&e.state.buffers.stencil.setTest(!1),this.renderToScreen&&(this._fsQuad.material=this._basic,this._basic.map=n.texture,e.setRenderTarget(null),e.clear(),this._fsQuad.render(e)),this.highPassUniforms.tDiffuse.value=n.texture,this.highPassUniforms.luminosityThreshold.value=this.threshold,this._fsQuad.material=this.materialHighPassFilter,e.setRenderTarget(this.renderTargetBright),e.clear(),this._fsQuad.render(e);let a=this.renderTargetBright;for(let l=0;l<this.nMips;l++)this._fsQuad.material=this.separableBlurMaterials[l],this.separableBlurMaterials[l].uniforms.colorTexture.value=a.texture,this.separableBlurMaterials[l].uniforms.direction.value=t.BlurDirectionX,e.setRenderTarget(this.renderTargetsHorizontal[l]),e.clear(),this._fsQuad.render(e),this.separableBlurMaterials[l].uniforms.colorTexture.value=this.renderTargetsHorizontal[l].texture,this.separableBlurMaterials[l].uniforms.direction.value=t.BlurDirectionY,e.setRenderTarget(this.renderTargetsVertical[l]),e.clear(),this._fsQuad.render(e),a=this.renderTargetsVertical[l];this._fsQuad.material=this.compositeMaterial,this.compositeMaterial.uniforms.bloomStrength.value=this.strength,this.compositeMaterial.uniforms.bloomRadius.value=this.radius,this.compositeMaterial.uniforms.bloomTintColors.value=this.bloomTintColors,e.setRenderTarget(this.renderTargetsHorizontal[0]),e.clear(),this._fsQuad.render(e),this._fsQuad.material=this.blendMaterial,this.copyUniforms.tDiffuse.value=this.renderTargetsHorizontal[0].texture,r&&e.state.buffers.stencil.setTest(!0),this.renderToScreen?(e.setRenderTarget(null),this._fsQuad.render(e)):(e.setRenderTarget(n),this._fsQuad.render(e)),e.setClearColor(this._oldClearColor,this._oldClearAlpha),e.autoClear=o}_getSeparableBlurMaterial(e){let i=[],n=e/3;for(let o=0;o<e;o++)i.push(.39894*Math.exp(-.5*o*o/(n*n))/n);let s=[],r=[];for(let o=1;o<e;o+=2){let a=i[o],l=o+1<e?i[o+1]:0,c=a+l;s.push((o*a+(o+1)*l)/c),r.push(c)}return new ve({defines:{KERNEL_PAIRS:s.length},uniforms:{colorTexture:{value:null},invSize:{value:new oe(.5,.5)},direction:{value:new oe(.5,.5)},centerWeight:{value:i[0]},gaussianOffsets:{value:s},gaussianWeights:{value:r}},vertexShader:`

				varying vec2 vUv;

				void main() {

					vUv = uv;
					gl_Position = projectionMatrix * modelViewMatrix * vec4( position, 1.0 );

				}`,fragmentShader:`

				#include <common>

				varying vec2 vUv;

				uniform sampler2D colorTexture;
				uniform vec2 invSize;
				uniform vec2 direction;
				uniform float centerWeight;
				uniform float gaussianOffsets[KERNEL_PAIRS];
				uniform float gaussianWeights[KERNEL_PAIRS];

				void main() {

					vec3 diffuseSum = texture2D( colorTexture, vUv ).rgb * centerWeight;

					for ( int i = 0; i < KERNEL_PAIRS; i ++ ) {

						vec2 uvOffset = direction * invSize * gaussianOffsets[ i ];
						vec3 sample1 = texture2D( colorTexture, vUv + uvOffset ).rgb;
						vec3 sample2 = texture2D( colorTexture, vUv - uvOffset ).rgb;
						diffuseSum += ( sample1 + sample2 ) * gaussianWeights[ i ];

					}

					gl_FragColor = vec4( diffuseSum, 1.0 );

				}`})}_getCompositeMaterial(e){return new ve({defines:{NUM_MIPS:e},uniforms:{blurTexture1:{value:null},blurTexture2:{value:null},blurTexture3:{value:null},blurTexture4:{value:null},blurTexture5:{value:null},bloomStrength:{value:1},bloomFactors:{value:null},bloomTintColors:{value:null},bloomRadius:{value:0}},vertexShader:`

				varying vec2 vUv;

				void main() {

					vUv = uv;
					gl_Position = projectionMatrix * modelViewMatrix * vec4( position, 1.0 );

				}`,fragmentShader:`

				varying vec2 vUv;

				uniform sampler2D blurTexture1;
				uniform sampler2D blurTexture2;
				uniform sampler2D blurTexture3;
				uniform sampler2D blurTexture4;
				uniform sampler2D blurTexture5;
				uniform float bloomStrength;
				uniform float bloomRadius;
				uniform float bloomFactors[NUM_MIPS];
				uniform vec3 bloomTintColors[NUM_MIPS];

				float lerpBloomFactor( const in float factor ) {

					float mirrorFactor = 1.2 - factor;
					return mix( factor, mirrorFactor, bloomRadius );

				}

				void main() {

					// 3.0 for backwards compatibility with previous alpha-based intensity
					vec3 bloom = 3.0 * bloomStrength * (
						lerpBloomFactor( bloomFactors[ 0 ] ) * bloomTintColors[ 0 ] * texture2D( blurTexture1, vUv ).rgb +
						lerpBloomFactor( bloomFactors[ 1 ] ) * bloomTintColors[ 1 ] * texture2D( blurTexture2, vUv ).rgb +
						lerpBloomFactor( bloomFactors[ 2 ] ) * bloomTintColors[ 2 ] * texture2D( blurTexture3, vUv ).rgb +
						lerpBloomFactor( bloomFactors[ 3 ] ) * bloomTintColors[ 3 ] * texture2D( blurTexture4, vUv ).rgb +
						lerpBloomFactor( bloomFactors[ 4 ] ) * bloomTintColors[ 4 ] * texture2D( blurTexture5, vUv ).rgb
					);

					float bloomAlpha = max( bloom.r, max( bloom.g, bloom.b ) );
					gl_FragColor = vec4( bloom, bloomAlpha );

				}`})}};ss.BlurDirectionX=new oe(1,0);ss.BlurDirectionY=new oe(0,1);var Mm=[new L(8956671),new L(16755455),new L(11206655),new L(16768426),new L(16772812),new L(16777215),new L(16746632),new L(8978312),new L(16777096),new L(8978431)],wm=class{scene;camera;renderer;blackHoleMesh;eventHorizonMesh;accretionDiskMesh;starPoints;group;diskUniforms;starUniforms;eventHorizonUniforms;lensingUniforms;composer;bloomPass;lensingPass;previousToneMapping=Gi;previousToneMappingExposure=1;config;clock=new ji;blackHoleScreenPos=new P;disposed=!1;animationFrameId=null;audioEffects;audioBass=0;audioMid=0;audioHigh=0;orientation={x:0,y:0,z:0};constructor(t,e,i,n={}){this.scene=t,this.camera=e,this.renderer=i;let s=pm();if(this.config={colorScheme:{...s.colorScheme,...n.colorScheme},core:{...s.core,...n.core},disk:{...s.disk,...n.disk},colors:{...s.colors,...n.colors},stars:{...s.stars,...n.stars},animation:{...s.animation,...n.animation},effects:{...s.effects,...n.effects},audioEffects:{...s.audioEffects,...n.audioEffects},scale:n.scale??s.scale},n.colorScheme?.scheme){this.config.colors=Fh(n.colorScheme.scheme);let r=zh(n.colorScheme.scheme);this.config.effects={...this.config.effects,...r}}this.audioEffects=this.config.audioEffects,this.group=new Yt,this.group.scale.setScalar(this.config.scale),this.scene.add(this.group),this.createBlackHole(),this.createEventHorizon(),this.createAccretionDisk(),this.createStarField(),this.composer=new _r(this.renderer),this.composer.addPass(new br(this.scene,this.camera)),this.bloomPass=new ss(new oe(this.renderer.domElement.width,this.renderer.domElement.height),this.config.effects.bloomIntensity,this.config.effects.bloomRadius,this.config.effects.bloomThreshold),this.composer.addPass(this.bloomPass),this.lensingPass=new ns(mm),this.lensingUniforms=this.lensingPass.uniforms,this.lensingUniforms.lensingStrength.value=this.config.effects.lensingStrength,this.lensingUniforms.lensingRadius.value=this.config.effects.lensingRadius,this.lensingUniforms.chromaticAberration.value=this.config.effects.chromaticAberration,this.lensingUniforms.aspectRatio.value=this.renderer.domElement.width/this.renderer.domElement.height,this.composer.addPass(this.lensingPass),this.previousToneMapping=this.renderer.toneMapping,this.previousToneMappingExposure=this.renderer.toneMappingExposure,this.renderer.toneMapping=En,this.renderer.toneMappingExposure=1.2,this.startAnimation()}createBlackHole(){let t=this.config.core.blackHoleRadius??this.config.core.radius,e=new Ui(t,128,64),i=new Wn({color:0});this.blackHoleMesh=new qe(e,i),this.blackHoleMesh.renderOrder=0,this.group.add(this.blackHoleMesh)}createEventHorizon(){let t=this.config.core.eventHorizonRadius??this.config.core.radius*1.05,e=new Ui(t,128,64);this.eventHorizonUniforms=_m(this.config.core.glowIntensity,this.config.core.pulseSpeed,this.camera.position);let i=bm(this.eventHorizonUniforms);this.eventHorizonMesh=new qe(e,i),this.group.add(this.eventHorizonMesh)}createAccretionDisk(){let t=(this.config.core.blackHoleRadius??this.config.core.radius)+this.config.disk.innerRadius,e=this.config.disk.outerRadius,i=new nn(t,e,256,128);this.diskUniforms=gm(t,e,this.config.colors,this.config.disk.flowSpeed,this.config.disk.noiseScale,this.config.disk.density);let n=vm(this.diskUniforms);this.accretionDiskMesh=new qe(i,n),this.accretionDiskMesh.rotation.x=this.config.disk.tiltAngle,this.accretionDiskMesh.renderOrder=1,this.group.add(this.accretionDiskMesh)}createStarField(){let t=new ft,e=this.config.stars.count,i=this.config.stars.fieldRadius,n=new Float32Array(e*3),s=new Float32Array(e*3),r=new Float32Array(e),o=new Float32Array(e);for(let l=0;l<e;l++){let c=l*3,h=Math.acos(-1+2*l/e),d=Math.sqrt(e*Math.PI)*h,u=Math.cbrt(Math.random())*i+100;n[c]=u*Math.sin(h)*Math.cos(d),n[c+1]=u*Math.sin(h)*Math.sin(d),n[c+2]=u*Math.cos(h);let f=Mm[Math.floor(Math.random()*Mm.length)].clone();f.multiplyScalar(Math.random()*.7+.3),s[c]=f.r,s[c+1]=f.g,s[c+2]=f.b,r[l]=Be.randFloat(.6,3),o[l]=Math.random()*Math.PI*2}t.setAttribute("position",new Ve(n,3)),t.setAttribute("color",new Ve(s,3)),t.setAttribute("size",new Ve(r,1)),t.setAttribute("twinkle",new Ve(o,1)),this.starUniforms=ym(this.renderer.getPixelRatio(),this.config.stars.twinkleSpeed);let a=xm(this.starUniforms);this.starPoints=new Ei(t,a),this.scene.add(this.starPoints)}startAnimation(){let t=Ri(),e=i=>{this.disposed||(this.animationFrameId=requestAnimationFrame(e),t(i)&&(this.update(),this.composer.render()))};e()}stopAnimation(){this.animationFrameId!==null&&(cancelAnimationFrame(this.animationFrameId),this.animationFrameId=null)}update(t){if(this.disposed)return;let e=Math.min(t??this.clock.getDelta(),.05),i=this.clock.getElapsedTime();this.updateAudio(),this.diskUniforms.uTime.value=i,this.starUniforms.uTime.value=i,this.eventHorizonUniforms.uTime.value=i,this.eventHorizonUniforms.uCameraPosition.value.copy(this.camera.position),this.audioEffects.enabled&&(this.diskUniforms.uAudioBass.value=this.audioBass*this.audioEffects.bassDiskGlow,this.diskUniforms.uAudioMid.value=this.audioMid*this.audioEffects.midDiskSpeed,this.starUniforms.uAudioHigh.value=this.audioHigh*this.audioEffects.highStarTwinkle,this.eventHorizonUniforms.uAudioBass.value=this.audioBass*this.audioEffects.bassDiskGlow),this.accretionDiskMesh.rotation.z+=e*this.config.animation.diskRotationSpeed,this.starPoints.rotation.y+=e*this.config.animation.starsRotationSpeed,this.starPoints.rotation.x+=e*this.config.animation.starsRotationSpeed*.3,this.blackHoleScreenPos.copy(this.blackHoleMesh.position),this.blackHoleScreenPos.applyMatrix4(this.group.matrixWorld),this.blackHoleScreenPos.project(this.camera),this.lensingUniforms.blackHoleScreenPos.value.set((this.blackHoleScreenPos.x+1)/2,(this.blackHoleScreenPos.y+1)/2)}updateAudio(){}setState(t){let e=this.config.audioEffects.reactivity;switch(t){case"listening":this.config.animation.diskRotationSpeed=.008,this.audioEffects.reactivity=e*1.5;break;case"thinking":this.config.animation.diskRotationSpeed=.015,this.diskUniforms.uFlowSpeed.value=this.config.disk.flowSpeed*1.5;break;case"speaking":this.config.animation.diskRotationSpeed=.01,this.audioEffects.reactivity=e*2;break;default:this.config.animation.diskRotationSpeed=.005,this.diskUniforms.uFlowSpeed.value=this.config.disk.flowSpeed,this.audioEffects.reactivity=e}}setAudioLevels(t,e,i){let n=this.audioEffects.smoothing;this.audioBass=Be.lerp(this.audioBass,t,1-n),this.audioMid=Be.lerp(this.audioMid,e,1-n),this.audioHigh=Be.lerp(this.audioHigh,i,1-n)}setColorScheme(t){this.config.colorScheme.scheme=t,this.config.colors=Fh(t);let e=zh(t);Object.assign(this.config.effects,e),Oh(this.diskUniforms,this.config.colors),this.updateEffects()}setColors(t){Object.assign(this.config.colors,t),Oh(this.diskUniforms,this.config.colors)}setCoreRadius(t){this.config.core.radius=t,this.setBlackHoleRadius(t),this.setEventHorizonRadius(t*1.05)}setBlackHoleRadius(t){this.config.core.blackHoleRadius=t,this.blackHoleMesh.geometry.dispose(),this.blackHoleMesh.geometry=new Ui(t,128,64);let e=t*1.05;this.config.core.eventHorizonRadius=e,this.eventHorizonMesh.geometry.dispose(),this.eventHorizonMesh.geometry=new Ui(e,128,64);let i=t+this.config.disk.innerRadius,n=this.config.disk.outerRadius;this.diskUniforms.uInnerRadius.value=i,this.accretionDiskMesh.geometry.dispose(),this.accretionDiskMesh.geometry=new nn(i,n,256,128)}setEventHorizonRadius(t){this.config.core.eventHorizonRadius=t,this.eventHorizonMesh.geometry.dispose(),this.eventHorizonMesh.geometry=new Ui(t,128,64)}setDiskOuterRadius(t){this.config.disk.outerRadius=t;let e=this.config.core.radius+this.config.disk.innerRadius;this.diskUniforms.uOuterRadius.value=t,this.accretionDiskMesh.geometry.dispose(),this.accretionDiskMesh.geometry=new nn(e,t,256,128)}setDiskInnerRadius(t){this.config.disk.innerRadius=t;let e=this.config.core.radius+t,i=this.config.disk.outerRadius;this.diskUniforms.uInnerRadius.value=e,this.accretionDiskMesh.geometry.dispose(),this.accretionDiskMesh.geometry=new nn(e,i,256,128)}setGlowIntensity(t){this.config.core.glowIntensity=t,this.eventHorizonUniforms.uGlowIntensity.value=t}setPulseSpeed(t){this.config.core.pulseSpeed=t,this.eventHorizonUniforms.uPulseSpeed.value=t}setDiskFlowSpeed(t){this.config.disk.flowSpeed=t,this.diskUniforms.uFlowSpeed.value=t}setDiskNoiseScale(t){this.config.disk.noiseScale=t,this.diskUniforms.uNoiseScale.value=t}setDiskDensity(t){this.config.disk.density=t,this.diskUniforms.uDensity.value=t}setDiskTiltAngle(t){this.config.disk.tiltAngle=t,this.accretionDiskMesh.rotation.x=t}setTwinkleSpeed(t){this.config.stars.twinkleSpeed=t,this.starUniforms.uTwinkleSpeed.value=t}setAutoRotate(t){this.config.animation.autoRotate=t}setDiskRotationSpeed(t){this.config.animation.diskRotationSpeed=t}setStarsRotationSpeed(t){this.config.animation.starsRotationSpeed=t}setBloomIntensity(t){this.config.effects.bloomIntensity=t,this.bloomPass.strength=t}setBloomThreshold(t){this.config.effects.bloomThreshold=t,this.bloomPass.threshold=t}setBloomRadius(t){this.config.effects.bloomRadius=t,this.bloomPass.radius=t}setLensingStrength(t){this.config.effects.lensingStrength=t,this.lensingUniforms.lensingStrength.value=t}setLensingRadius(t){this.config.effects.lensingRadius=t,this.lensingUniforms.lensingRadius.value=t}setChromaticAberration(t){this.config.effects.chromaticAberration=t,this.lensingUniforms.chromaticAberration.value=t}setScale(t){this.config.scale=t,this.group.scale.setScalar(t)}setCameraZoom(t){this.camera.zoom=t,this.camera.updateProjectionMatrix()}getCameraZoom(){return this.camera.zoom}setAudioEnabled(t){this.audioEffects.enabled=t,t||(this.diskUniforms.uAudioBass.value=0,this.diskUniforms.uAudioMid.value=0,this.starUniforms.uAudioHigh.value=0,this.eventHorizonUniforms.uAudioBass.value=0)}setAudioReactivity(t){this.audioEffects.reactivity=t}updateEffects(){this.bloomPass.strength=this.config.effects.bloomIntensity,this.bloomPass.threshold=this.config.effects.bloomThreshold,this.bloomPass.radius=this.config.effects.bloomRadius,this.lensingUniforms.lensingStrength.value=this.config.effects.lensingStrength,this.lensingUniforms.lensingRadius.value=this.config.effects.lensingRadius,this.lensingUniforms.chromaticAberration.value=this.config.effects.chromaticAberration}getColorScheme(){return{...this.config.colorScheme}}getColors(){return{...this.config.colors}}getScale(){return this.config.scale}getConfig(){return JSON.parse(JSON.stringify(this.config))}getGroup(){return this.group}getMesh(){return this.blackHoleMesh}setOrientation(t,e,i){this.orientation={x:t,y:e,z:i},this.group.rotation.x=t,this.group.rotation.y=e,this.group.rotation.z=i}getOrientation(){return{...this.orientation}}onResize(t,e){this.composer.setSize(t,e),this.bloomPass.resolution.set(t,e),this.lensingUniforms.aspectRatio.value=t/e,this.starUniforms.uPixelRatio.value=this.renderer.getPixelRatio()}dispose(){this.disposed||(this.disposed=!0,this.stopAnimation(),this.renderer.toneMapping=this.previousToneMapping,this.renderer.toneMappingExposure=this.previousToneMappingExposure,this.composer.dispose(),this.bloomPass.dispose(),this.lensingPass.dispose(),this.blackHoleMesh.geometry.dispose(),this.eventHorizonMesh.geometry.dispose(),this.accretionDiskMesh.geometry.dispose(),this.starPoints.geometry.dispose(),this.blackHoleMesh.material.dispose(),this.eventHorizonMesh.material.dispose(),this.accretionDiskMesh.material.dispose(),this.starPoints.material.dispose(),this.group.remove(this.blackHoleMesh),this.group.remove(this.eventHorizonMesh),this.group.remove(this.accretionDiskMesh),this.scene.remove(this.starPoints),this.scene.remove(this.group))}};var Tm={particleCount:12e3,particleSize:.1,faceScale:2.8,color:"#aaccff",secondaryColor:"#7744dd",opacity:.9,mouthAmplitude:.7,breathingSpeed:1,breathingAmplitude:.006,driftSpeed:.18,driftAmplitude:.002,speakingReactivity:1.6,listeningPulse:.35,thinkingSpeed:1.8,ambientParticles:40,ambientRadius:4.2,depthSpread:1.1},Em={reactivity:1.6,smoothing:.8,mouthScale:2.4,eyeScale:.3,ambientScale:.35};function Rm(t,e,i,n,s){let r=[],o=new Map,a=["forehead","leftEyebrow","rightEyebrow","leftEye","rightEye","nose","cheeks","mouth","mouthInner","chin","faceSurface","ambient"];for(let g of a)o.set(g,{indices:[],basePositions:[]});let l=0,c=(g,y,m,p)=>{let x=y*e,E=m*e,_=p*e;r.push(x,E,_);let T=o.get(g);T.indices.push(l),T.basePositions.push(x,E,_),l++},h=Math.max(2500,t),d=Math.max(80,Math.round(Math.sqrt(h*.75))),u=Math.max(110,Math.round(Math.sqrt(h*1.35)));for(let g=0;g<u;g++)for(let y=0;y<d;y++){let m=y/(d-1)*2-1,p=1.1-g/(u-1)*2.3,x=Cm(p);if(x<=.01||Math.abs(m)>x)continue;let E=QS(m,p)*i;c(eM(m,p),m,p,E)}for(let g=0;g<n;g++){let y=Math.acos(2*Math.random()-1),m=Math.random()*Math.PI*2,p=(.6+Math.random()*.8)*s;c("ambient",p*Math.sin(y)*Math.cos(m)/e,p*Math.sin(y)*Math.sin(m)/e,p*Math.cos(y)*.2/e)}let f=[];for(let g of a){let y=o.get(g);y.indices.length!==0&&f.push({name:g,indices:y.indices,basePositions:new Float32Array(y.basePositions)})}return{positions:new Float32Array(r),regions:f,totalCount:l}}function Cm(t){if(t>1){let i=(t-1)/.1;return Math.max(0,.45*(1-i))}if(t>.4)return .62-(t-.4)/.6*.17;if(t>-.1)return .62+(.1-Math.abs(t-.1))*.06;if(t>-.6)return .64*(1-(-t-.1)/.5*.35);if(t>-1)return .42*(1-(-t-.6)/.4*.55);let e=(-t-1)/.2;return Math.max(0,.19*(1-e))}function QS(t,e){let i=Cm(e);if(i<.01)return 0;let n=t/i,s=Math.sqrt(Math.max(0,1-n*n*.85))*.55,r=(e+.1)/1.2;s*=.6+.4*Math.sqrt(Math.max(0,1-r*r*.4)),s+=bi(t,e,0,.38,.35,.05)*.08,s+=bi(t,e,-.3,.35,.12,.04)*.06,s+=bi(t,e,.3,.35,.12,.04)*.06,s-=bi(t,e,-.28,.18,.12,.07)*.2,s-=bi(t,e,.28,.18,.12,.07)*.2;let o=Am(e,.25,0)*Am(e,-.35,-.15);return s+=Math.exp(-t*t/.006)*o*.25,s+=bi(t,e,0,-.28,.06,.05)*.28,s+=bi(t,e,-.08,-.3,.04,.03)*.06,s+=bi(t,e,.08,-.3,.04,.03)*.06,s+=bi(t,e,-.42,0,.15,.12)*.08,s+=bi(t,e,.42,0,.15,.12)*.08,s-=Math.exp(-t*t/.002)*tM(e,-.35,.06)*.06,s+=bi(t,e,0,-.42,.18,.03)*.07,s+=bi(t,e,0,-.48,.16,.03)*.05,s+=bi(t,e,0,-.8,.12,.1)*.1,s-=bi(t,e,-.5,.3,.1,.1)*.04,s-=bi(t,e,.5,.3,.1,.1)*.04,s}function eM(t,e){let i=Math.abs(t);return Ll(t,e,-.28,.18,.13,.08)?"leftEye":Ll(t,e,.28,.18,.13,.08)?"rightEye":Ll(t,e,-.28,.34,.16,.035)?"leftEyebrow":Ll(t,e,.28,.34,.16,.035)?"rightEyebrow":i<.1&&e<.2&&e>-.35?"nose":i<.16&&e>-.48&&e<-.41?"mouthInner":i<.22&&e>-.54&&e<-.36?"mouth":e<-.65&&i<.25?"chin":i>.28&&e>-.5&&e<.15?"cheeks":e>.4?"forehead":"faceSurface"}function bi(t,e,i,n,s,r){let o=(t-i)/s,a=(e-n)/r,l=o*o+a*a;return l<1?(1-l)*(1-l):0}function tM(t,e,i){let n=(t-e)/i,s=n*n;return s<1?(1-s)*(1-s):0}function Am(t,e,i){let n=Math.max(0,Math.min(1,(t-e)/(i-e)));return n*n*(3-2*n)}function Ll(t,e,i,n,s,r){let o=(t-i)/s,a=(e-n)/r;return o*o+a*a<1}function Mo(t,e){return t.find(i=>i.name===e)}var iM=`
  attribute float size;
  attribute float alpha;
  attribute vec3 customColor;
  varying float vAlpha;
  varying vec3 vColor;

  void main() {
    vAlpha = alpha;
    vColor = customColor;
    vec4 mvPosition = modelViewMatrix * vec4(position, 1.0);
    gl_PointSize = size * (80.0 / -mvPosition.z);
    gl_Position = projectionMatrix * mvPosition;
  }
`,nM=`
  varying float vAlpha;
  varying vec3 vColor;

  void main() {
    vec2 center = gl_PointCoord - vec2(0.5);
    float dist = length(center);
    if (dist > 0.5) discard;

    float softEdge = 1.0 - smoothstep(0.15, 0.5, dist);
    float glow = exp(-dist * dist * 10.0);
    float finalAlpha = vAlpha * mix(softEdge, glow, 0.5);

    gl_FragColor = vec4(vColor, finalAlpha);
  }
`,Pm=class{scene;camera;renderer;audio;points;geometry;material;group;config;regions=[];totalCount=0;positionsAttr;sizesAttr;alphasAttr;colorsAttr;basePositions;baseSizes;baseAlphas;currentState="idle";clock=new ji;disposed=!1;animationFrameId=null;audioEffects;smoothedAudio=0;smoothedBass=0;smoothedMid=0;smoothedHigh=0;listeningBlend=0;thinkingBlend=0;speakingBlend=0;targetListening=0;targetThinking=0;targetSpeaking=0;mouthOpenAmount=0;targetMouthOpen=0;constructor(t){this.scene=t.scene,this.camera=t.camera,this.renderer=t.renderer,this.audio=t.audio,this.config={...Tm,...t},this.audioEffects={...Em},this.group=new Yt,this.buildGeometry(),this.createMaterial(),this.createPoints(),this.scene.add(this.group),this.startAnimation()}buildGeometry(){let{positions:t,regions:e,totalCount:i}=Rm(this.config.particleCount,this.config.faceScale,this.config.depthSpread,this.config.ambientParticles,this.config.ambientRadius);this.regions=e,this.totalCount=i,this.geometry=new ft,this.basePositions=new Float32Array(t);let n=new Float32Array(t),s=new Float32Array(i),r=new Float32Array(i),o=new Float32Array(i*3),a=new L(this.config.color),l=new L(this.config.secondaryColor),c=new Set(Mo(e,"ambient")?.indices??[]),h=1/0,d=-1/0;for(let f=0;f<i;f++){if(c.has(f))continue;let g=n[f*3+2];g<h&&(h=g),g>d&&(d=g)}let u=d-h||1;for(let f=0;f<i;f++){let g=c.has(f);s[f]=g?this.config.particleSize*(.15+Math.random()*.25):this.config.particleSize*(.7+Math.random()*.5),r[f]=g?this.config.opacity*(.04+Math.random()*.1):this.config.opacity*(.55+Math.random()*.45);let y=n[f*3+2],m=g?.5+Math.random()*.5:1-Math.max(0,Math.min(1,(y-h)/u)),p=a.clone().lerp(l,m*.8);o[f*3]=p.r,o[f*3+1]=p.g,o[f*3+2]=p.b}this.baseSizes=new Float32Array(s),this.baseAlphas=new Float32Array(r),this.positionsAttr=new Ve(n,3),this.sizesAttr=new Ve(s,1),this.alphasAttr=new Ve(r,1),this.colorsAttr=new Ve(o,3),this.geometry.setAttribute("position",this.positionsAttr),this.geometry.setAttribute("size",this.sizesAttr),this.geometry.setAttribute("alpha",this.alphasAttr),this.geometry.setAttribute("customColor",this.colorsAttr)}createMaterial(){this.material=new ve({vertexShader:iM,fragmentShader:nM,transparent:!0,depthWrite:!1,blending:zt})}createPoints(){this.points=new Ei(this.geometry,this.material),this.group.add(this.points)}startAnimation(){let t=Ri(),e=i=>{this.disposed||(this.animationFrameId=requestAnimationFrame(e),t(i)&&this.update())};e()}stopAnimation(){this.animationFrameId!==null&&(cancelAnimationFrame(this.animationFrameId),this.animationFrameId=null)}update(){if(this.disposed)return;let t=this.clock.getElapsedTime(),e=Math.min(this.clock.getDelta(),.05);this.updateAudioAnalysis(),this.updateBlends(e),this.updateMouth(e,t),this.animateParticles(t),this.positionsAttr.needsUpdate=!0,this.sizesAttr.needsUpdate=!0,this.alphasAttr.needsUpdate=!0,this.renderer.render(this.scene,this.camera)}updateAudioAnalysis(){if(!this.audio.getAnalyser())return;let t=this.audio.getFrequencyData();if(!t||t.length===0)return;let e=t.length,i=Math.floor(e*.1),n=Math.floor(e*.4),s=0,r=0,o=0;for(let l=0;l<i;l++)s+=t[l];for(let l=i;l<n;l++)r+=t[l];for(let l=n;l<e;l++)o+=t[l];s=s/i/255,r=r/(n-i)/255,o=o/(e-n)/255;let a=this.audioEffects.smoothing;this.smoothedBass=this.smoothedBass*a+s*(1-a),this.smoothedMid=this.smoothedMid*a+r*(1-a),this.smoothedHigh=this.smoothedHigh*a+o*(1-a),this.smoothedAudio=this.smoothedBass*.5+this.smoothedMid*.35+this.smoothedHigh*.15}updateBlends(t){this.listeningBlend+=(this.targetListening-this.listeningBlend)*5*t,this.thinkingBlend+=(this.targetThinking-this.thinkingBlend)*5*t,this.speakingBlend+=(this.targetSpeaking-this.speakingBlend)*5*t}updateMouth(t,e){if(this.currentState==="speaking"){let i=.06+(Math.sin(e*16)*.5+.5)*.08+(Math.sin(e*23+1.3)*.5+.5)*.04,n=this.smoothedAudio*this.audioEffects.reactivity,s=Math.max(n,i);this.targetMouthOpen=s*this.config.mouthAmplitude*this.audioEffects.mouthScale}else this.targetMouthOpen=0;this.mouthOpenAmount+=(this.targetMouthOpen-this.mouthOpenAmount)*10*t}animateParticles(t){let e=this.positionsAttr.array,i=this.sizesAttr.array,n=this.alphasAttr.array,s=this.basePositions,r=this.config.faceScale;i.set(this.baseSizes),n.set(this.baseAlphas);let o=Math.sin(t*this.config.breathingSpeed)*this.config.breathingAmplitude,a=t*this.config.driftSpeed;for(let l of this.regions){let c=l.name,h=c==="ambient",d=c==="mouth"||c==="mouthInner",u=c==="chin",f=c==="leftEye"||c==="rightEye",g=c==="leftEyebrow"||c==="rightEyebrow",y=c==="cheeks";for(let m=0;m<l.indices.length;m++){let p=l.indices[m],x=p*3,E=s[x],_=s[x+1],T=s[x+2],w=0,v=0,S=0;w+=E*o,v+=_*o,S+=T*o*.5;let I=p*1.618;if(w+=Math.sin(a+I)*this.config.driftAmplitude*r,v+=Math.cos(a*.7+I*.5)*this.config.driftAmplitude*r,S+=Math.sin(a*.5+I*1.3)*this.config.driftAmplitude*r*.3,d&&this.speakingBlend>.01){let C=_<-.45*r?-1:1,U=this.mouthOpenAmount*r;v+=C*U*(c==="mouthInner"?1.5:.8);let k=this.smoothedHigh*.02*r*this.speakingBlend*this.audioEffects.reactivity;w+=Math.sin(t*18+p)*k,v+=Math.cos(t*22+p*.7)*k}if(u&&this.speakingBlend>.01&&(v-=this.mouthOpenAmount*.4*r),y&&this.speakingBlend>.01&&(w+=Math.sign(E)*this.smoothedBass*.025*r*this.speakingBlend*this.audioEffects.reactivity),f&&this.speakingBlend>.01&&(v-=this.smoothedAudio*.008*r*this.speakingBlend*this.audioEffects.reactivity),g&&this.listeningBlend>.01&&(v+=this.listeningBlend*.03*r,v+=this.smoothedMid*.015*r*this.listeningBlend),this.listeningBlend>.01&&!h){let C=Math.sin(t*3+p*.08)*this.config.listeningPulse*this.listeningBlend;S+=C*.01*r}if(this.thinkingBlend>.01&&!h){let C=Math.sin(t*this.config.thinkingSpeed+(E+_)/r*3);S+=C*.012*r*this.thinkingBlend}if(h){let C=this.smoothedAudio*this.audioEffects.ambientScale*this.speakingBlend*this.audioEffects.reactivity,U=C*.4*r;w+=Math.sin(t*1.5+p*.3)*U,v+=Math.cos(t*1.2+p*.7)*U,n[p]=Math.min(1,.05+C*.4)}e[x]=E+w,e[x+1]=_+v,e[x+2]=T+S,d&&this.speakingBlend>.01&&(i[p]=this.config.particleSize*(.7+p%4*.08)*(1+this.smoothedAudio*.6*this.speakingBlend))}}}setState(t){this.currentState=t,this.targetListening=t==="listening"?1:0,this.targetThinking=t==="thinking"?1:0,this.targetSpeaking=t==="speaking"?1:0}setColor(t){this.config.color=t,this.rebuildColors()}setSecondaryColor(t){this.config.secondaryColor=t,this.rebuildColors()}setParticleSize(t){this.config.particleSize=Math.max(.02,t);let e=this.sizesAttr.array,i=new Set(Mo(this.regions,"ambient")?.indices??[]);for(let n=0;n<this.totalCount;n++)e[n]=i.has(n)?this.config.particleSize*(.15+Math.random()*.25):this.config.particleSize*(.7+Math.random()*.5);this.baseSizes=new Float32Array(e),this.sizesAttr.needsUpdate=!0}setOpacity(t){this.config.opacity=t;let e=this.alphasAttr.array,i=new Set(Mo(this.regions,"ambient")?.indices??[]);for(let n=0;n<this.totalCount;n++)e[n]=i.has(n)?t*(.04+Math.random()*.1):t*(.55+Math.random()*.45);this.baseAlphas=new Float32Array(e),this.alphasAttr.needsUpdate=!0}setFaceScale(t){this.config.faceScale=t,this.rebuild()}setDepthSpread(t){this.config.depthSpread=t,this.rebuild()}setMouthAmplitude(t){this.config.mouthAmplitude=t}setBreathingSpeed(t){this.config.breathingSpeed=t}setBreathingAmplitude(t){this.config.breathingAmplitude=t}setDriftSpeed(t){this.config.driftSpeed=t}setDriftAmplitude(t){this.config.driftAmplitude=t}setListeningPulse(t){this.config.listeningPulse=t}setThinkingSpeed(t){this.config.thinkingSpeed=t}setSpeakingReactivity(t){this.config.speakingReactivity=t,this.audioEffects.reactivity=t}setScale(t){this.group.scale.setScalar(t)}getScale(){return this.group.scale.x}setAudioLevels(t,e,i){let n=this.audioEffects.smoothing;this.smoothedBass=this.smoothedBass*n+t*(1-n),this.smoothedMid=this.smoothedMid*n+e*(1-n),this.smoothedHigh=this.smoothedHigh*n+i*(1-n),this.smoothedAudio=this.smoothedBass*.5+this.smoothedMid*.35+this.smoothedHigh*.15}setAmbientParticles(t){this.config.ambientParticles=t,this.rebuild()}setAmbientRadius(t){this.config.ambientRadius=t,this.rebuild()}getConfig(){return{...this.config}}getGroup(){return this.group}getMesh(){return this.points}rebuildColors(){let t=this.colorsAttr.array,e=new L(this.config.color),i=new L(this.config.secondaryColor),n=new Set(Mo(this.regions,"ambient")?.indices??[]),s=this.positionsAttr.array,r=1/0,o=-1/0;for(let l=0;l<this.totalCount;l++){if(n.has(l))continue;let c=s[l*3+2];c<r&&(r=c),c>o&&(o=c)}let a=o-r||1;for(let l=0;l<this.totalCount;l++){let c=n.has(l),h=s[l*3+2],d=c?.5+Math.random()*.5:(1-Math.max(0,Math.min(1,(h-r)/a)))*.8,u=e.clone().lerp(i,d);t[l*3]=u.r,t[l*3+1]=u.g,t[l*3+2]=u.b}this.colorsAttr.needsUpdate=!0}rebuild(){this.group.remove(this.points),this.geometry.dispose(),this.buildGeometry(),this.createPoints()}dispose(){this.disposed||(this.disposed=!0,this.stopAnimation(),this.geometry.dispose(),this.material.dispose(),this.group.remove(this.points),this.scene.remove(this.group))}};var Im={"light-brown":{base:"#8f4b24",secondary:"#b06a34",accent:"#e2a24d",limbal:"#3b1d10",collarette:"#a35a2c",crypt:"#2a160d",streak:"#f0b265"},hazel:{base:"#6b4b23",secondary:"#a37229",accent:"#d0a73c",limbal:"#2b190a",collarette:"#845223",crypt:"#1d1208",streak:"#d6b45b"},"blue-grey":{base:"#5f7692",secondary:"#9bb6cc",accent:"#dceaf7",limbal:"#1a2533",collarette:"#9a8673",crypt:"#132338",streak:"#e8f3ff"},"green-blue":{base:"#2f8f84",secondary:"#4ac1aa",accent:"#a1e75c",limbal:"#12483e",collarette:"#3ea892",crypt:"#0d3129",streak:"#9fe5b2"}};function sM(){return{irisRadius:.94,pupilRadius:.22,limbalRingWidth:.06}}function rM(){return{fiberDensity:168,fiberSharpness:1,radialStreakStrength:.98,collaretteStrength:.72,limbalIntensity:1.02,noiseStrength:.28,cryptStrength:.9,furrowStrength:.72,ringContrast:.82,sectorMix:.56,pigmentMottleStrength:.95,spokesStrength:.9,innerRingStrength:.92}}function oM(){return{shimmerSpeed:.16,shimmerStrength:.1,patternFlow:.24,patternRotation:.08}}function aM(){return{enabled:!0,reactivity:1,pupilResponse:.22,shimmerResponse:.35,smoothing:.82}}function lM(){return{enabled:!0,sensitivity:1,pupilMotion:!0,pupilMotionStrength:.12}}function Dm(){return{palettePreset:"hazel",geometry:sM(),detail:rM(),color:Im.hazel,animation:oM(),audioEffects:aM(),follow:lM(),scale:5}}function Hh(t){return Im[t]}var Lm=class{scene;camera;renderer;group;irisMesh;irisMaterial;config;uniforms;clock=new ji;animationFrameId=null;disposed=!1;audioLevel=0;audio;currentState="idle";followTarget=new oe(0,0);followCurrent=new oe(0,0);removePointerMoveHandler=null;lastPointerClientX=null;lastPointerClientY=null;pointerMotionEnergy=0;constructor(t,e,i,n={}){this.scene=t,this.camera=e,this.renderer=i;let s=Dm();this.config={palettePreset:n.palettePreset??s.palettePreset,geometry:{...s.geometry,...n.geometry},detail:{...s.detail,...n.detail},color:{...s.color,...n.color},animation:{...s.animation,...n.animation},audioEffects:{...s.audioEffects,...n.audioEffects},follow:{...s.follow,...n.follow},scale:n.scale??s.scale},n.palettePreset&&(this.config.color={...Hh(n.palettePreset),...this.config.color}),this.audio=n.audio,this.group=new Yt,this.group.scale.setScalar(this.config.scale),this.scene.add(this.group),this.createIris(),this.setupPointerFollow(),this.startAnimation()}setupPointerFollow(){if(typeof window>"u")return;let t=this.renderer.domElement,e=i=>{let n=t.getBoundingClientRect();if(n.width<=0||n.height<=0)return;let s=(i.clientX-n.left)/n.width*2-1,r=(i.clientY-n.top)/n.height*2-1,o=.35*this.config.follow.sensitivity;if(this.followTarget.set(Be.clamp(s*o,-.5,.5),Be.clamp(r*o,-.5,.5)),this.config.follow.pupilMotion){if(this.lastPointerClientX!==null&&this.lastPointerClientY!==null){let a=i.clientX-this.lastPointerClientX,l=i.clientY-this.lastPointerClientY,c=Math.hypot(a,l);this.pointerMotionEnergy=Math.min(1,this.pointerMotionEnergy+c*.0075)}this.lastPointerClientX=i.clientX,this.lastPointerClientY=i.clientY}};window.addEventListener("pointermove",e,{passive:!0}),this.removePointerMoveHandler=()=>window.removeEventListener("pointermove",e)}createIris(){let t=new Ct(2,2,1,1);this.uniforms={uTime:new W(0),uIrisRadius:new W(this.config.geometry.irisRadius),uPupilRadius:new W(this.config.geometry.pupilRadius),uLimbalRingWidth:new W(this.config.geometry.limbalRingWidth),uFiberDensity:new W(this.config.detail.fiberDensity),uFiberSharpness:new W(this.config.detail.fiberSharpness),uRadialStreakStrength:new W(this.config.detail.radialStreakStrength),uCollaretteStrength:new W(this.config.detail.collaretteStrength),uLimbalIntensity:new W(this.config.detail.limbalIntensity),uNoiseStrength:new W(this.config.detail.noiseStrength),uCryptStrength:new W(this.config.detail.cryptStrength),uFurrowStrength:new W(this.config.detail.furrowStrength),uRingContrast:new W(this.config.detail.ringContrast),uSectorMix:new W(this.config.detail.sectorMix),uPigmentMottleStrength:new W(this.config.detail.pigmentMottleStrength),uSpokesStrength:new W(this.config.detail.spokesStrength),uInnerRingStrength:new W(this.config.detail.innerRingStrength),uShimmerStrength:new W(this.config.animation.shimmerStrength),uPatternFlow:new W(this.config.animation.patternFlow),uPatternRotation:new W(this.config.animation.patternRotation),uBaseColor:new W(new L(this.config.color.base)),uSecondaryColor:new W(new L(this.config.color.secondary)),uAccentColor:new W(new L(this.config.color.accent)),uLimbalColor:new W(new L(this.config.color.limbal)),uCollaretteColor:new W(new L(this.config.color.collarette)),uCryptColor:new W(new L(this.config.color.crypt)),uStreakColor:new W(new L(this.config.color.streak))},this.irisMaterial=new ve({uniforms:this.uniforms,transparent:!0,depthWrite:!1,vertexShader:`
        varying vec2 vPos;
        void main() {
          vPos = position.xy;
          gl_Position = projectionMatrix * modelViewMatrix * vec4(position, 1.0);
        }
      `,fragmentShader:`
        varying vec2 vPos;
        uniform float uTime;
        uniform float uIrisRadius;
        uniform float uPupilRadius;
        uniform float uLimbalRingWidth;
        uniform float uFiberDensity;
        uniform float uFiberSharpness;
        uniform float uRadialStreakStrength;
        uniform float uCollaretteStrength;
        uniform float uLimbalIntensity;
        uniform float uNoiseStrength;
        uniform float uCryptStrength;
        uniform float uFurrowStrength;
        uniform float uRingContrast;
        uniform float uSectorMix;
        uniform float uPigmentMottleStrength;
        uniform float uSpokesStrength;
        uniform float uInnerRingStrength;
        uniform float uShimmerStrength;
        uniform float uPatternFlow;
        uniform float uPatternRotation;
        uniform vec3 uBaseColor;
        uniform vec3 uSecondaryColor;
        uniform vec3 uAccentColor;
        uniform vec3 uLimbalColor;
        uniform vec3 uCollaretteColor;
        uniform vec3 uCryptColor;
        uniform vec3 uStreakColor;

        float hash(vec2 p) {
          return fract(sin(dot(p, vec2(127.1, 311.7))) * 43758.5453123);
        }

        float noise(vec2 p) {
          vec2 i = floor(p);
          vec2 f = fract(p);
          float a = hash(i);
          float b = hash(i + vec2(1.0, 0.0));
          float c = hash(i + vec2(0.0, 1.0));
          float d = hash(i + vec2(1.0, 1.0));
          vec2 u = f * f * (3.0 - 2.0 * f);
          return mix(a, b, u.x) + (c - a) * u.y * (1.0 - u.x) + (d - b) * u.x * u.y;
        }

        float fbm(vec2 p) {
          float value = 0.0;
          float amplitude = 0.5;
          for (int i = 0; i < 5; i++) {
            value += amplitude * noise(p);
            p *= 2.01;
            amplitude *= 0.5;
          }
          return value;
        }

        float ringBands(float angle, float radialFlow, float harmonic, float flowMul) {
          return 0.5 + 0.5 * sin(angle * harmonic + radialFlow * flowMul);
        }

        void main() {
          vec2 p = vPos;
          float r = length(p);

          if (r > uIrisRadius) discard;

          float irisSpan = max(0.001, uIrisRadius - uPupilRadius);
          float radial = clamp((r - uPupilRadius) / irisSpan, 0.0, 1.0);
          float invRadial = 1.0 - radial;
          float pupilFeather = irisSpan * 0.08;
          float pupilMask = 1.0 - smoothstep(uPupilRadius - pupilFeather, uPupilRadius + pupilFeather, r);
          float irisMask = 1.0 - pupilMask;

          vec2 pNorm = (r > 0.00001) ? (p / r) : vec2(1.0, 0.0);
          float rot = uTime * uPatternRotation;
          float cs = cos(rot);
          float sn = sin(rot);
          vec2 angleVec = mat2(cs, -sn, sn, cs) * pNorm;
          float angle = atan(angleVec.y, angleVec.x);
          float radialFlow = radial + uTime * (0.06 + uPatternFlow * 0.18);
          vec2 tissueDrift = vec2(
            sin(uTime * 0.37 + angle * 2.3),
            cos(uTime * 0.31 - angle * 2.1)
          ) * (0.03 * (0.4 + 0.6 * uPatternFlow)) * (0.25 + 0.75 * radial);
          vec2 sampleP = p + tissueDrift;
          float noiseWarp = fbm(vec2(
            r * 8.0 + radialFlow * 4.0 + uNoiseStrength * 0.35 + sampleP.x * 2.2,
            angleVec.x * (2.7 + uNoiseStrength * 0.8) + angleVec.y * (1.9 + uNoiseStrength * 0.6)
          )) * 0.3;
          float angleWarp = angle + noiseWarp * 0.6;
          float harmonic = max(1.0, floor(uFiberDensity + 0.5));
          // Non-periodic fiber synthesis: domain-warped radial streak ridges.
          // Avoid strong sinusoidal bands that looked like "snake" lines.
          float angle01 = (angle + 3.141592653589793) / 6.283185307179586;
          float sectorCell = floor(angle01 * 34.0);
          float radialCell = floor(radial * 22.0);
          float sectorRand = hash(vec2(sectorCell, radialCell));
          float radialWarp = (fbm(vec2(
            angleVec.x * 8.0 + radialFlow * 4.0,
            angleVec.y * 8.0 - radialFlow * 3.0
          )) - 0.5) * (0.26 + 0.52 * uNoiseStrength);
          float thetaWarp = (fbm(vec2(
            angleVec.x * 14.0 + radialFlow * 7.0,
            angleVec.y * 14.0 - radialFlow * 6.0
          )) - 0.5) * 0.34;
          float streakCoord = (angleWarp + thetaWarp) * (harmonic * mix(0.72, 1.35, sectorRand));
          float radialCut = radialFlow * (38.0 + 24.0 * sectorRand) + radialWarp * 26.0;
          float fiberCarrier = fbm(vec2(
            cos(streakCoord) * 4.6 + radialCut,
            sin(streakCoord) * 4.6 + radialCut * 0.35
          ));
          float ridgedA = 1.0 - abs(2.0 * fiberCarrier - 1.0);
          float ridgedB = 1.0 - abs(2.0 * fbm(vec2(
            cos(streakCoord * 1.7) * 7.0 + radialCut * 1.3,
            sin(streakCoord * 1.7) * 7.0 - radialCut * 0.8
          )) - 1.0);
          float ridgedC = 1.0 - abs(2.0 * fbm(vec2(
            cos(streakCoord * 2.6) * 10.0 + radialCut * 1.9,
            sin(streakCoord * 2.6) * 10.0 - radialCut * 1.4
          )) - 1.0);
          float fibers = ridgedA * 0.42 + ridgedB * 0.34 + ridgedC * 0.24;
          float fiberSharp = mix(1.45, 0.25, clamp(uFiberSharpness, 0.0, 1.5) / 1.5);
          fibers = pow(clamp(fibers, 0.0, 1.0), fiberSharp);
          float fiberContinuity = smoothstep(0.22, 0.9, fbm(vec2(
            angleVec.x * 15.0 + radialFlow * 19.0,
            angleVec.y * 15.0 - radialFlow * 13.0
          )));
          float microCuts = smoothstep(0.66, 0.95, fbm(vec2(
            angleVec.x * 36.0 + radialFlow * 31.0,
            angleVec.y * 36.0 - radialFlow * 27.0
          )));
          fibers *= mix(0.58, 1.34, fiberContinuity);
          fibers *= (1.0 - microCuts * (0.22 + 0.3 * uNoiseStrength));

          // Crypts and furrows produce dark irregular tear-like details.
          float crypts = fbm(vec2(
            angleVec.x * 11.0 + radialFlow * 3.6,
            angleVec.y * 11.0 + radialFlow * 8.4
          ));
          float furrows = fbm(vec2(
            angleVec.x * 24.0 + radialFlow * 8.0,
            angleVec.y * 24.0 + radialFlow * 17.0
          ));
          float cryptMask = smoothstep(0.54, 0.84, crypts) * smoothstep(0.08, 0.86, radial);
          float furrowMask = smoothstep(0.58, 0.9, furrows) * smoothstep(0.12, 0.96, radial);

          // Collarette: broken ring surrounding pupil with high contrast.
          float collaretteCenter = uPupilRadius + irisSpan * 0.18;
          float collaretteBand = exp(-pow((r - collaretteCenter) / (irisSpan * 0.11), 2.0));
          float collaretteBreakup = fbm(vec2(
            angleVec.x * 8.0 + radialFlow * 5.4,
            angleVec.y * 8.0 + radialFlow * 13.0
          ));
          float collaretteMask = collaretteBand * (0.55 + 0.95 * collaretteBreakup);

          // Limbal ring with organic breakup.
          float limbalBase = smoothstep(uIrisRadius - uLimbalRingWidth, uIrisRadius, r);
          float limbalBreak = 0.68 + 0.5 * fbm(vec2(
            angleVec.x * 6.5 + radialFlow * 3.0,
            angleVec.y * 6.5 + radialFlow * 11.5
          ));
          float limbalMask = limbalBase * limbalBreak;

          // Radial depth variation from pupil to edge.
          float depthBands = 0.5 + 0.5 * sin(
            radialFlow * 22.0 +
            angleVec.x * 1.2 + angleVec.y * 1.0 +
            fbm(vec2(radialFlow * 10.0 + angleVec.x * 3.0, angleVec.y * 4.0 + radialFlow * 2.0)) * 2.0
          );
          float warmSpeckles = smoothstep(0.64, 0.92, fbm(vec2(
            angleVec.x * 26.0 + radialFlow * 22.0,
            angleVec.y * 26.0 + radialFlow * 38.0
          )));

          float sectorTintNoise = fbm(vec2(
            cos(angleWarp) * 2.8 + radial * 1.7 + uTime * 0.08,
            sin(angleWarp) * 2.8 - radial * 1.1 - uTime * 0.05
          ));
          float sectorTint = mix(1.0 - uSectorMix * 0.18, 1.0 + uSectorMix * 0.18, sectorTintNoise);
          float spokeNoise = fbm(vec2(
            cos(angleWarp) * (4.0 + harmonic * 0.25) + radialFlow * 6.0,
            sin(angleWarp) * (4.0 + harmonic * 0.25) - radialFlow * 5.0
          ));
          float spokeRidged = 1.0 - abs(2.0 * spokeNoise - 1.0);
          float spokeMask = smoothstep(0.44, 0.9, spokeRidged) * smoothstep(0.05, 0.96, radial);
          float pigmentMottle = fbm(vec2(
            sampleP.x * (12.0 + uNoiseStrength * 4.0) + radialFlow * 5.0,
            sampleP.y * (12.0 + uNoiseStrength * 4.0) - radialFlow * 4.0
          ));
          float pigmentMask = smoothstep(0.32, 0.82, pigmentMottle) * smoothstep(0.07, 0.99, radial);
          float innerRingCenter = uPupilRadius + irisSpan * 0.11;
          float innerRing = exp(-pow((r - innerRingCenter) / (irisSpan * 0.045), 2.0));
          float innerRingBreak = 0.62 + 0.42 * fbm(vec2(
            angleVec.x * 16.0 + radialFlow * 9.0,
            angleVec.y * 16.0 + radialFlow * 15.0
          ));
          float innerRingMask = innerRing * innerRingBreak;
          float cryptLineMap = smoothstep(0.5, 0.92, crypts) * smoothstep(0.07, 0.9, radial);
          float furrowLineMap = smoothstep(0.54, 0.95, furrows) * smoothstep(0.16, 1.0, radial);

          float shimmer = (sin(uTime * 0.82 + angleWarp * 20.0 + radialFlow * 9.0) * 0.5 + 0.5) * (0.28 + 0.72 * invRadial);
          float microPits = smoothstep(0.62, 0.92, fbm(vec2(
            angleVec.x * 46.0 + radialFlow * 74.0,
            angleVec.y * 46.0 + radialFlow * 89.0
          )));
          float poreGrain = fbm(vec2(
            angleVec.x * 82.0 + radialFlow * 31.0,
            angleVec.y * 82.0 - radialFlow * 27.0
          ));
          float poreMask = smoothstep(0.68, 0.96, poreGrain) * smoothstep(0.14, 0.96, radial);
          float sphincterStriae = smoothstep(0.0, 0.42, invRadial) * smoothstep(0.18, 1.0, fibers);
          float melaninRing = smoothstep(0.72, 1.0, radial);
          float irisShadow = smoothstep(0.0, 0.62, radial) * (0.55 + 0.45 * (0.5 + 0.5 * pNorm.y));

          vec3 color = mix(uSecondaryColor, uBaseColor, pow(radial, 0.85));
          color = mix(color, uStreakColor, fibers * uRadialStreakStrength * (0.18 + 0.46 * invRadial));
          color = mix(color, uSecondaryColor, fibers * (0.1 + 0.2 * (1.0 - sectorRand)));
          color = mix(color, uAccentColor, warmSpeckles * 0.26);
          color += (depthBands - 0.5) * (0.16 + 0.26 * uRingContrast);
          color = mix(color, uCollaretteColor, collaretteMask * uCollaretteStrength * 0.92);
          color += warmSpeckles * uNoiseStrength * 0.42 * uAccentColor;
          color = mix(color, uCryptColor, cryptMask * uCryptStrength * 0.78);
          color = mix(color, uStreakColor, spokeMask * uSpokesStrength * 0.98);
          color = mix(color, uAccentColor, pigmentMask * uPigmentMottleStrength * 0.74);
          color = mix(color, uLimbalColor, innerRingMask * uInnerRingStrength * 0.86);
          color = mix(color, uCryptColor, cryptLineMap * uCryptStrength * 0.66);
          color -= furrowLineMap * (0.05 + 0.24 * uFurrowStrength);
          color -= furrowMask * (0.07 + 0.28 * uFurrowStrength);
          color -= melaninRing * 0.18;
          color += uCollaretteColor * (0.08 + 0.3 * uCollaretteStrength) * sphincterStriae;
          color += shimmer * uShimmerStrength * 0.06;
          color -= microPits * 0.11 * (0.65 + 0.45 * uNoiseStrength);
          color -= poreMask * 0.07;
          color *= sectorTint;
          color = mix(color, uLimbalColor, limbalMask * uLimbalIntensity);
          color *= 0.88 + 0.12 * irisShadow;

          // Slight center darkening and peripheral falloff for natural depth.
          float innerShade = smoothstep(uPupilRadius, uPupilRadius + irisSpan * 0.28, r);
          float outerShade = 1.0 - smoothstep(uIrisRadius - irisSpan * 0.25, uIrisRadius, r);
          color *= 0.88 + 0.12 * innerShade;
          color *= 0.86 + 0.14 * outerShade;
          color = clamp(color, 0.0, 1.0);

          // Add a thin corneal sheen and catchlights so the iris reads less "flat".
          float cornea = sqrt(max(0.0, 1.0 - clamp((r / uIrisRadius) * (r / uIrisRadius), 0.0, 1.0)));
          vec3 normal = normalize(vec3(pNorm * sqrt(max(0.0, 1.0 - cornea * cornea)), cornea));
          vec3 lightA = normalize(vec3(-0.28, 0.42, 0.86));
          vec3 lightB = normalize(vec3(0.34, -0.22, 0.9));
          vec3 viewDir = vec3(0.0, 0.0, 1.0);
          float fresnel = pow(1.0 - max(dot(normal, viewDir), 0.0), 2.6);
          float specA = pow(max(dot(normal, lightA), 0.0), 72.0);
          float specB = pow(max(dot(normal, lightB), 0.0), 120.0) * 0.68;
          float corneaHighlight = (specA + specB) * (0.18 + 0.2 * (0.5 + 0.5 * sin(uTime * 0.32)));

          vec3 pupilColor = vec3(0.018, 0.018, 0.02);
          pupilColor += vec3(0.012, 0.01, 0.008) * (1.0 - cornea);
          vec3 mixed = mix(pupilColor, color, irisMask);
          mixed += vec3(0.82, 0.88, 0.96) * corneaHighlight * (0.3 + 0.7 * irisMask);
          mixed += vec3(0.06, 0.09, 0.14) * fresnel * (0.45 + 0.55 * irisMask);

          gl_FragColor = vec4(clamp(mixed, 0.0, 1.0), 1.0);
        }
      `}),this.irisMesh=new qe(t,this.irisMaterial),this.group.add(this.irisMesh)}startAnimation(){let t=Ri(),e=i=>{this.disposed||(this.animationFrameId=requestAnimationFrame(e),t(i)&&(this.update(),this.renderer.render(this.scene,this.camera)))};e()}stopAnimation(){this.animationFrameId!==null&&(cancelAnimationFrame(this.animationFrameId),this.animationFrameId=null)}update(t){if(this.disposed)return;let e=Math.min(t??this.clock.getDelta(),.05);this.uniforms.uTime.value+=e*(.5+this.config.animation.shimmerSpeed);let i=this.uniforms.uTime.value,n=Math.sin(i*.42)*.02+Math.sin(i*.93)*.008,s=Math.cos(i*.39)*.017+Math.sin(i*.88)*.007;this.config.follow.enabled?(this.followCurrent.lerp(this.followTarget,.11),this.irisMesh.rotation.y=this.followCurrent.x+n*.45,this.irisMesh.rotation.x=this.followCurrent.y+s*.45):(this.followTarget.set(n,s),this.followCurrent.lerp(this.followTarget,.15),this.irisMesh.rotation.y=this.followCurrent.x,this.irisMesh.rotation.x=this.followCurrent.y),this.irisMesh.rotation.z=Math.sin(i*.31)*(.006+this.config.animation.patternRotation*.04),this.config.follow.pupilMotion?this.pointerMotionEnergy*=.93:this.pointerMotionEnergy=0;let r=this.config.follow.pupilMotion?this.pointerMotionEnergy*this.config.follow.pupilMotionStrength:0,o=this.config.geometry.pupilRadius;if(this.config.audioEffects.enabled){let a=!1;if(this.audio){let h=this.getBandLevels(this.audio.getFrequencyData());a=h.bass>.01||h.mid>.01||h.high>.01,this.setAudioLevels(h.bass,h.mid,h.high)}if(!a&&this.currentState==="speaking"){let h=this.uniforms.uTime.value,d=.16+(Math.sin(h*11)*.5+.5)*.34;this.audioLevel=Be.lerp(this.audioLevel,d,.24)}let l=Math.pow(Be.clamp(this.audioLevel,0,1),.72),c=o+l*this.config.audioEffects.pupilResponse*.9+r;this.uniforms.uPupilRadius.value=Be.clamp(c,.12,.5),this.uniforms.uShimmerStrength.value=this.config.animation.shimmerStrength+l*this.config.audioEffects.shimmerResponse}else this.uniforms.uPupilRadius.value=Be.clamp(o+r,.12,.5)}getBandLevels(t){let e=t.length;if(!e)return{bass:0,mid:0,high:0};let i=Math.max(1,Math.floor(e*.12)),n=Math.max(i+1,Math.floor(e*.45)),s=0,r=0,o=0;for(let h=0;h<e;h++){let d=(t[h]??0)/255;h<i?s+=d:h<n?r+=d:o+=d}let a=i,l=Math.max(1,n-i),c=Math.max(1,e-n);return{bass:s/a,mid:r/l,high:o/c}}setState(t){this.currentState=t,t==="listening"?(this.setShimmerStrength(.22),this.setPatternFlow(.36)):t==="thinking"?(this.setShimmerStrength(.28),this.setShimmerSpeed(.36),this.setPatternRotation(.2),this.setPatternFlow(.48)):t==="speaking"?(this.setShimmerStrength(.3),this.setPatternFlow(.62)):(this.setShimmerStrength(.18),this.setShimmerSpeed(.28),this.setPatternRotation(.08),this.setPatternFlow(.24))}setPalettePreset(t){this.config.palettePreset=t,this.setColors(Hh(t))}setColors(t){this.config.color={...this.config.color,...t},this.uniforms.uBaseColor.value.set(this.config.color.base),this.uniforms.uSecondaryColor.value.set(this.config.color.secondary),this.uniforms.uAccentColor.value.set(this.config.color.accent),this.uniforms.uLimbalColor.value.set(this.config.color.limbal),this.uniforms.uCollaretteColor.value.set(this.config.color.collarette),this.uniforms.uCryptColor.value.set(this.config.color.crypt),this.uniforms.uStreakColor.value.set(this.config.color.streak)}setIrisRadius(t){this.config.geometry.irisRadius=t,this.uniforms.uIrisRadius.value=t}setPupilRadius(t){this.config.geometry.pupilRadius=t,this.uniforms.uPupilRadius.value=t}setLimbalRingWidth(t){this.config.geometry.limbalRingWidth=t,this.uniforms.uLimbalRingWidth.value=t}setFiberDensity(t){this.config.detail.fiberDensity=t,this.uniforms.uFiberDensity.value=t}setFiberSharpness(t){this.config.detail.fiberSharpness=t,this.uniforms.uFiberSharpness.value=t}setRadialStreakStrength(t){this.config.detail.radialStreakStrength=t,this.uniforms.uRadialStreakStrength.value=t}setCollaretteStrength(t){this.config.detail.collaretteStrength=t,this.uniforms.uCollaretteStrength.value=t}setLimbalIntensity(t){this.config.detail.limbalIntensity=t,this.uniforms.uLimbalIntensity.value=t}setNoiseStrength(t){this.config.detail.noiseStrength=t,this.uniforms.uNoiseStrength.value=t}setCryptStrength(t){this.config.detail.cryptStrength=t,this.uniforms.uCryptStrength.value=t}setFurrowStrength(t){this.config.detail.furrowStrength=t,this.uniforms.uFurrowStrength.value=t}setRingContrast(t){this.config.detail.ringContrast=t,this.uniforms.uRingContrast.value=t}setSectorMix(t){this.config.detail.sectorMix=t,this.uniforms.uSectorMix.value=t}setPigmentMottleStrength(t){this.config.detail.pigmentMottleStrength=t,this.uniforms.uPigmentMottleStrength.value=t}setSpokesStrength(t){this.config.detail.spokesStrength=t,this.uniforms.uSpokesStrength.value=t}setInnerRingStrength(t){this.config.detail.innerRingStrength=t,this.uniforms.uInnerRingStrength.value=t}setShimmerSpeed(t){this.config.animation.shimmerSpeed=t}setShimmerStrength(t){this.config.animation.shimmerStrength=t,this.uniforms.uShimmerStrength.value=t}setPatternFlow(t){this.config.animation.patternFlow=t,this.uniforms.uPatternFlow.value=t}setPatternRotation(t){this.config.animation.patternRotation=t,this.uniforms.uPatternRotation.value=t}setScale(t){this.config.scale=t,this.group.scale.setScalar(t)}setFollowEnabled(t){this.config.follow.enabled=t}setFollowSensitivity(t){this.config.follow.sensitivity=t}setFollowPupilMotion(t){this.config.follow.pupilMotion=t,t||(this.pointerMotionEnergy=0,this.lastPointerClientX=null,this.lastPointerClientY=null)}setFollowPupilMotionStrength(t){this.config.follow.pupilMotionStrength=Be.clamp(t,0,.35)}setAudioEnabled(t){this.config.audioEffects.enabled=t}setAudioReactivity(t){this.config.audioEffects.reactivity=t}setPupilResponse(t){this.config.audioEffects.pupilResponse=t}setShimmerResponse(t){this.config.audioEffects.shimmerResponse=t}setAudioSmoothing(t){this.config.audioEffects.smoothing=t}setAudioLevels(t,e,i){let n=(t*.45+e*.35+i*.2)*this.config.audioEffects.reactivity,s=this.config.audioEffects.smoothing;this.audioLevel=Be.lerp(this.audioLevel,n,1-s)}getScale(){return this.config.scale}getConfig(){return JSON.parse(JSON.stringify(this.config))}getMesh(){return this.irisMesh}dispose(){this.disposed||(this.disposed=!0,this.stopAnimation(),this.removePointerMoveHandler?.(),this.removePointerMoveHandler=null,this.irisMesh.geometry.dispose(),this.irisMaterial.dispose(),this.group.remove(this.irisMesh),this.scene.remove(this.group))}};var Sr={"holo-cyan":{primary:"#3ef2ff",secondary:"#127f8c",accent:"#e8ffff",alert:"#ff3d6e",background:"#010b0e",backgroundGlow:"#06343d"},"neon-violet":{primary:"#46c4ff",secondary:"#9a35ff",accent:"#d4f6ff",alert:"#ff3fc0",background:"#04020c",backgroundGlow:"#1c0a3c"},"arc-white":{primary:"#a8e2ff",secondary:"#2f6fa8",accent:"#ffffff",alert:"#ffb347",background:"#02060c",backgroundGlow:"#0c2238"},"alert-amber":{primary:"#ffb23d",secondary:"#8f4c14",accent:"#fff2d8",alert:"#ff3b30",background:"#0b0502",backgroundGlow:"#2c1606"}};function wo(t){return{...Sr[t]}}function Vh(){return{palettePreset:"holo-cyan",color:wo("holo-cyan"),intensity:1,reactivity:1,rotationSpeed:1,parallax:1,quality:"high",backdrop:!0,labels:!0,title:"J.A.R.V.I.S.",scale:1,panels:!0,grid:!0,depth:1}}var Gh={low:{dust:450,bokeh:0,sparks:96,bloomScale:.75,grain:!1},medium:{dust:1300,bokeh:16,sparks:192,bloomScale:.9,grain:!1},high:{dust:2400,bokeh:26,sparks:320,bloomScale:1,grain:!0}};var cM=100;function rs(t,e){return e<=0?1:1-Math.exp(-t/e)}function Ul(t){return t<0?0:t>1?1:t}var Wh=class{bandCount;minHz;maxHz;noiseFloor;levelAttackMs;levelReleaseMs;bandAttackMs;bandReleaseMs;onsetRefractoryMs;raw;sorted;previousRaw;smoothed;ranges;rangesKey="";level=0;bass=0;mid=0;high=0;peak=.5;fluxMean=0;sinceOnsetMs=Number.POSITIVE_INFINITY;sinceActiveMs=Number.POSITIVE_INFINITY;peakHz=0;constructor(t={}){this.bandCount=Math.max(8,Math.floor(t.bandCount??64)),this.minHz=t.minHz??90,this.maxHz=t.maxHz??7500,this.noiseFloor=t.noiseFloor??.3,this.levelAttackMs=t.levelAttackMs??22,this.levelReleaseMs=t.levelReleaseMs??170,this.bandAttackMs=t.bandAttackMs??16,this.bandReleaseMs=t.bandReleaseMs??130,this.onsetRefractoryMs=t.onsetRefractoryMs??110,this.raw=new Float32Array(this.bandCount),this.sorted=new Float32Array(this.bandCount),this.previousRaw=new Float32Array(this.bandCount),this.smoothed=new Float32Array(this.bandCount),this.ranges=new Int32Array(this.bandCount*2)}reset(){this.raw.fill(0),this.previousRaw.fill(0),this.smoothed.fill(0),this.level=0,this.bass=0,this.mid=0,this.high=0,this.peak=.5,this.fluxMean=0,this.sinceOnsetMs=Number.POSITIVE_INFINITY,this.sinceActiveMs=Number.POSITIVE_INFINITY,this.peakHz=0}analyze(t,e,i){let n=Math.min(cM,Math.max(0,i)),s=t.length;if(s===0)return this.decayToSilence(n);let r=e/(2*s);this.ensureRanges(s,r);let o=this.noiseFloor,a=0,l=0,c=0;for(let F=0;F<this.bandCount;F++){let X=this.ranges[F*2],H=this.ranges[F*2+1],te=0;for(let Pe=X;Pe<H;Pe++){let Z=t[Pe]??0;Z>te&&(te=Z)}let q=te/255;q>c&&(c=q);let J=Ul((q-o)/(1-o));this.raw[F]=J;let ie=F/(this.bandCount-1),Me=ie<.08?.55:ie>.78?.45:1;a+=J*Me,l+=Me}this.sorted.set(this.raw),this.sorted.sort();let h=Math.max(1,Math.floor(this.bandCount/4)),d=0;for(let F=this.bandCount-h;F<this.bandCount;F++)d+=this.sorted[F];let u=(l>0?a/l:0)*.4+d/h*.6,f=rs(n,4e3);this.peak=Math.max(u,this.peak+(.22-this.peak)*f);let g=Math.min(2.6,Math.max(1,.8/Math.max(this.peak,.12))),y=0;for(let F=0;F<this.bandCount;F++){let X=this.raw[F]-this.previousRaw[F];X>0&&(y+=X),this.previousRaw[F]=this.raw[F]}y/=this.bandCount;let m=this.fluxMean*1.65+.011;this.fluxMean+=(y-this.fluxMean)*rs(n,450),this.sinceOnsetMs+=n;let p=0;y>m&&u>.06&&this.sinceOnsetMs>=this.onsetRefractoryMs&&(p=Ul(.35+(y-m)*9),this.sinceOnsetMs=0);let x=Ul(u*g);this.level+=(x-this.level)*rs(n,x>this.level?this.levelAttackMs:this.levelReleaseMs);let E=Math.sqrt(g),_=rs(n,this.bandAttackMs),T=rs(n,this.bandReleaseMs),w=0,v=0,S=0,I=Math.floor(this.bandCount*.22),C=Math.floor(this.bandCount*.66);for(let F=0;F<this.bandCount;F++){let X=Ul(this.raw[F]*E),H=this.smoothed[F],te=H+(X-H)*(X>H?_:T);this.smoothed[F]=te,F<I?w+=te:F<C?v+=te:S+=te}this.bass=w/Math.max(1,I),this.mid=v/Math.max(1,C-I),this.high=S/Math.max(1,this.bandCount-C);let U=Math.max(1,Math.floor(80/r)),k=Math.min(s-1,Math.ceil(1e3/r)),O=-1,R=0;for(let F=U;F<=k;F++){let X=t[F]??0;X>R&&(R=X,O=F)}if(O>=0&&R/255>o){let F=O*r;this.peakHz=this.peakHz===0?F:this.peakHz+(F-this.peakHz)*rs(n,90)}else this.peakHz+=(0-this.peakHz)*rs(n,300),this.peakHz<1&&(this.peakHz=0);return u>.025?this.sinceActiveMs=0:this.sinceActiveMs+=n,{level:this.level,bass:this.bass,mid:this.mid,high:this.high,spectrum:this.smoothed,onset:p,peakHz:this.peakHz,db:c>0?-90+c*80:-90,active:this.sinceActiveMs<300}}decayToSilence(t){let e=rs(t,this.levelReleaseMs);this.level-=this.level*e;for(let i=0;i<this.bandCount;i++)this.smoothed[i]=this.smoothed[i]*(1-e),this.previousRaw[i]=0;return this.bass-=this.bass*e,this.mid-=this.mid*e,this.high-=this.high*e,this.sinceActiveMs+=t,this.sinceOnsetMs+=t,{level:this.level,bass:this.bass,mid:this.mid,high:this.high,spectrum:this.smoothed,onset:0,peakHz:0,db:-90,active:!1}}ensureRanges(t,e){let i=`${t}:${e}`;if(i===this.rangesKey)return;this.rangesKey=i;let n=this.maxHz/this.minHz;for(let s=0;s<this.bandCount;s++){let r=this.minHz*Math.pow(n,s/this.bandCount),o=this.minHz*Math.pow(n,(s+1)/this.bandCount),a=Math.min(t-1,Math.max(0,Math.floor(r/e))),l=Math.min(t,Math.max(a+1,Math.ceil(o/e)));this.ranges[s*2]=a,this.ranges[s*2+1]=l}}};function Um(t,e,i){let n=i.length;if(n===0)return;let s=e/(2*n),r=Math.max(0,Math.sin(t*Math.PI*2*4.3))*.65+Math.max(0,Math.sin(t*Math.PI*2*2.7+1.3))*.35,o=.55+.45*Math.max(0,Math.sin(t*.9)),a=Math.pow(r,1.4)*o,l=120+35*Math.sin(t*1.7),c=[{hz:520+140*Math.sin(t*3.1),width:180,gain:1},{hz:1500+400*Math.sin(t*2.3+.7),width:320,gain:.7},{hz:2600+300*Math.sin(t*1.9+2.1),width:420,gain:.45}];for(let h=0;h<n;h++){let d=h*s;if(d<60||d>9e3){i[h]=0;continue}let u=Math.pow(Math.cos(Math.PI*d/l),8),f=0;for(let m of c){let p=(d-m.hz)/m.width;f+=m.gain*Math.exp(-p*p)}let g=.18*Math.exp(-d/4e3),y=a*(.5+.5*u)*Math.min(1,f+g);i[h]=Math.max(0,Math.min(255,Math.round(60+y*175)))}}var To=Math.PI*2;function Nl(t){let e=t>>>0;return()=>{e=e+1831565813>>>0;let i=e;return i=Math.imul(i^i>>>15,i|1),i^=i+Math.imul(i^i>>>7,i|61),((i^i>>>14)>>>0)/4294967296}}function Pt(t){return{width:.004,z:0,role:"primary",opacity:.6,arcStart:0,arcLength:To,dashCount:0,dashDuty:1,tickCount:0,tickLength:0,tickWidth:.004,majorEvery:0,majorScale:1,nodeCount:0,nodeSize:.02,nodeDensity:1,speed:0,meter:!1,audioGain:.6,bootDelay:0,runners:0,runnerSpeed:1,wall:0,gyroTilt:0,gyroSpeed:0,...t}}function km(){return[Pt({radius:.115,width:.006,z:.3,opacity:.9,audioGain:1.2,bootDelay:.05,runners:1,runnerSpeed:1.6}),Pt({radius:.19,width:.012,z:.24,opacity:.75,dashCount:3,dashDuty:.72,speed:.35,audioGain:1,bootDelay:.1,wall:.08}),Pt({radius:.265,width:.004,z:.17,opacity:.6,tickCount:72,tickLength:.035,tickWidth:.006,majorEvery:6,majorScale:1.8,speed:-.12,bootDelay:.16,runners:2,runnerSpeed:-.8}),Pt({radius:.36,width:.005,z:.11,role:"secondary",opacity:.8,dashCount:48,dashDuty:.5,speed:.22,bootDelay:.22}),Pt({radius:.44,width:.003,z:.06,opacity:.5,nodeCount:8,nodeSize:.018,nodeDensity:.8,speed:-.06,bootDelay:.28,runners:2,runnerSpeed:.6}),Pt({radius:.47,width:0,z:.02,role:"secondary",opacity:.45,tickCount:12,tickLength:.2,tickWidth:.003,speed:.04,audioGain:.3,bootDelay:.3}),Pt({radius:.7,width:.004,z:-.02,opacity:.55,dashCount:160,dashDuty:.32,speed:-.1,bootDelay:.34}),Pt({radius:.74,width:.003,z:-.04,role:"secondary",opacity:.6,bootDelay:.36,wall:.22,runners:3,runnerSpeed:.5}),Pt({radius:1.06,width:.005,z:.05,opacity:.85,tickCount:180,tickLength:.028,tickWidth:.004,majorEvery:5,majorScale:1.9,speed:.05,audioGain:.8,bootDelay:.45,wall:.14,runners:2,runnerSpeed:-.45}),Pt({radius:1.13,width:.014,z:.12,opacity:.8,arcStart:.4,dashCount:3,dashDuty:.8,speed:-.18,audioGain:.9,bootDelay:.55,runners:3,runnerSpeed:.9}),Pt({radius:1.22,width:.028,z:.2,opacity:.95,arcStart:Math.PI*.69,arcLength:Math.PI*1.62,dashCount:72,dashDuty:.62,meter:!0,audioGain:0,bootDelay:.62,wall:.06}),Pt({radius:1.34,width:.004,z:-.18,role:"secondary",opacity:.75,arcStart:1.1,arcLength:Math.PI*1.4,nodeCount:14,nodeSize:.022,nodeDensity:.7,speed:.07,bootDelay:.7,runners:2,runnerSpeed:.7}),Pt({radius:1.4,width:.004,z:0,opacity:.55,tickCount:90,tickLength:.02,tickWidth:.003,majorEvery:9,majorScale:2,speed:.12,bootDelay:.75,runners:2,runnerSpeed:1.1,gyroTilt:.32,gyroSpeed:.11}),Pt({radius:1.47,width:.006,z:-.3,opacity:.45,dashCount:240,dashDuty:.28,speed:-.03,bootDelay:.78}),Pt({radius:1.56,width:.005,z:0,role:"secondary",opacity:.6,arcStart:.3,arcLength:Math.PI*1.55,speed:-.09,bootDelay:.82,runners:3,runnerSpeed:-.8,gyroTilt:.42,gyroSpeed:-.08}),Pt({radius:1.62,width:.003,z:-.45,role:"secondary",opacity:.6,arcStart:2.2,arcLength:Math.PI*.9,tickCount:48,tickLength:-.04,tickWidth:.004,speed:.09,bootDelay:.86}),Pt({radius:1.9,width:.004,z:-.65,role:"secondary",opacity:.45,dashCount:5,dashDuty:.86,speed:-.025,audioGain:.3,bootDelay:.95,runners:2,runnerSpeed:.35}),Pt({radius:2.35,width:.003,z:-.9,role:"secondary",opacity:.36,arcStart:4.1,arcLength:Math.PI*1.25,tickCount:30,tickLength:.05,tickWidth:.004,speed:.018,audioGain:.2,bootDelay:1.05,runners:1,runnerSpeed:-.25}),Pt({radius:2.9,width:.005,z:-1.2,role:"secondary",opacity:.26,dashCount:2,dashDuty:.7,speed:-.012,audioGain:.15,bootDelay:1.15,runners:2,runnerSpeed:.2}),Pt({radius:3.6,width:.003,z:-1.5,role:"secondary",opacity:.2,bootDelay:1.25,runners:1,runnerSpeed:-.12}),Pt({radius:4.5,width:.004,z:-1.9,role:"secondary",opacity:.14,arcStart:.8,arcLength:Math.PI*1.2,speed:.006,bootDelay:1.35})]}var hM=[.03,.08,.13,.07,.02],Nm=[{radius:.775,thickness:.016,cells:220,fill:.6},{radius:.832,thickness:.06,cells:170,fill:.9},{radius:.9,thickness:.085,cells:140,fill:.95},{radius:.962,thickness:.042,cells:180,fill:.82},{radius:.998,thickness:.012,cells:280,fill:.5}];function Fm(t=388817){let e=Nl(t),i=[];Nm.forEach((n,s)=>{let r=To/n.cells,o=0;for(;o<n.cells;){if(e()>n.fill){o+=1;continue}let a=e()<.32?2+Math.floor(e()*2):1,l=r*a*(.6+e()*.35),c=(o+a*.5)*r+(e()-.5)*r*.3;i.push({angle:c,radius:n.radius+(e()-.5)*n.thickness*.35,arc:l,thickness:n.thickness*(.6+e()*.5),row:s,seed:e(),z:(e()-.5)*.05,kind:0,depth:hM[s]*(.55+e()*.9)}),o+=a}});for(let n=0;n<72;n++){let s=.7+e()*.42;i.push({angle:e()*To,radius:s,arc:(.006+e()*.02)/s,thickness:.006+e()*.014,row:e()<.5?0:Nm.length-1,seed:e(),z:(e()-.5)*.3,kind:e()<.33?1:0,depth:.008+e()*.02})}return i}var uM=[[1,0],[Math.SQRT1_2,Math.SQRT1_2],[0,1],[-Math.SQRT1_2,Math.SQRT1_2],[-1,0],[-Math.SQRT1_2,-Math.SQRT1_2],[0,-1],[Math.SQRT1_2,-Math.SQRT1_2]];function dM(t,e){return(Math.round(Math.atan2(e,t)/(Math.PI/4))%8+8)%8}function zm(t=49452){let e=Nl(t),i=[],n=[1.38,1.52,1.66,1.95],s=0;for(;i.length<30&&s<400;){s++;let r=e()*To;if(Math.abs(Math.sin(r))<.42)continue;let o=n[Math.floor(e()*n.length)],a=Math.cos(r)*o,l=Math.sin(r)*o,c=[[a,l]],h=.12+e()*.38;a+=Math.cos(r)*h,l+=Math.sin(r)*h,c.push([a,l]);let d=dM(Math.cos(r),Math.sin(r)),u=1+Math.floor(e()*2);for(let f=0;f<u;f++){d=(d+(e()<.5?1:7)+(e()<.3?1:0))%8;let[g,y]=uM[d],m=.25+e()*.9,p=a+g*m,x=l+y*m;if(Math.hypot(p,x)>4.3||Math.hypot(p,x)<1.4)break;a=p,l=x,c.push([a,l])}i.push({points:c,width:e()<.2?.009:.005,boost:.6+e()*.6,seed:e(),pad:e()<.75})}return i.push({points:[[-1.28,-.98],[-2.4,-.98],[-4.2,-.98]],width:.016,boost:1.5,seed:.37,pad:!1}),i.push({points:[[1.3,1.02],[2.2,1.02],[3.6,1.02]],width:.007,boost:.7,seed:.81,pad:!1}),i}function Om(t){if(t==="wide"){let e=150*Math.PI/180,i=-25*Math.PI/180,n=Math.cos(e)*1.25,s=Math.sin(e)*1.25,r=Math.cos(i)*1.25,o=Math.sin(i)*1.25;return[{points:[[n,s],[-1.66,s]],width:.005,boost:1.1,seed:.13,pad:!0},{points:[[r,o],[1.66,o]],width:.005,boost:1.1,seed:.57,pad:!0}]}return[{points:[[0,1.25],[0,1.5]],width:.005,boost:1.1,seed:.13,pad:!0},{points:[[0,-1.25],[0,-1.5]],width:.005,boost:1.1,seed:.57,pad:!0}]}function Xh(t){return t==="wide"?{title:{x:-2.22,y:.625,width:1.1,height:.44,align:"right"},telemetry:{x:2.22,y:-.528,width:1.1,height:.5,align:"left"}}:{title:{x:0,y:1.79,width:1.5,height:.44,align:"center"},telemetry:{x:0,y:-1.82,width:1.5,height:.5,align:"center"}}}function Bm(){let t=e=>({shape:"caret",x:Math.cos(e)*1.29,y:Math.sin(e)*1.29,z:.1,width:.032,height:.026,rotation:e-Math.PI/2,role:"primary",opacity:.85});return[{shape:"bracket",x:0,y:1.085,z:.08,width:.12,height:.05,rotation:0,role:"primary",opacity:1},{shape:"square",x:1.035,y:-.02,z:.06,width:.03,height:.022,rotation:0,role:"accent",opacity:1},t(Math.PI/4),t(3*Math.PI/4),t(5*Math.PI/4),t(7*Math.PI/4)]}function Hm(t,e=53335){let i=Nl(e),n=[];for(let s=0;s<t;s++){let r=.35+Math.pow(i(),.75)*4.6,o=i()*To;n.push({x:r,y:o,z:(i()-.6)*3.4,seed:i(),kind:i()<.05?1:0,stream:i()<.42?1:0})}return n}function Vm(t,e=45262){let i=Nl(e),n=[];for(let s=0;s<t;s++){let r=i()<.72,o=(i()-.5)*9,a=r?-1.2-i()*2.4:(i()-.5)*6;if(Math.hypot(o,a)<2){let l=Math.atan2(a,o);o=Math.cos(l)*2.2,a=Math.sin(l)*2.2}n.push({x:o,y:a,z:i()<.7?.9+i()*2.2:-1.5-i()*1.8,seed:i(),kind:i()<.16?1:0})}return n}var Ci=`
  #define TAU 6.28318530718
  #define PI 3.14159265359

  float hash11(float p) {
    p = fract(p * 0.1031);
    p *= p + 33.33;
    p *= p + p;
    return fract(p);
  }

  float hash21(vec2 p) {
    vec3 p3 = fract(vec3(p.xyx) * 0.1031);
    p3 += dot(p3, p3.yzx + 33.33);
    return fract((p3.x + p3.y) * p3.z);
  }

  // Coverage of a band of the given half-width at distance d, given the pixel size.
  float aaBand(float d, float halfWidth, float px) {
    float w = max(halfWidth, px * 0.5);
    float coverage = 1.0 - smoothstep(w - px * 0.5, w + px * 0.5, d);
    return coverage * clamp(halfWidth / w, 0.0, 1.0);
  }

  // A light comet travelling around a circle: sharp head, exponential tail behind it.
  // along: 0..1 around the circle; count: comets per turn; phase: integrated flow; speed:
  // signed turns per unit of phase.
  float comet(float along, float count, float phase, float speed, float seed) {
    if (count < 0.5) return 0.0;
    float dir = speed < 0.0 ? -1.0 : 1.0;
    float f = fract(dir * along * count - phase * abs(speed) + seed);
    return pow(f, 26.0);
  }
`,qh=`
  varying vec2 vPos;
  void main() {
    vPos = position.xy;
    gl_Position = projectionMatrix * modelViewMatrix * vec4(position, 1.0);
  }
`,Gm=`
  precision highp float;
  ${Ci}

  varying vec2 vPos;

  uniform vec3 uColor;
  uniform vec3 uHot;
  uniform float uOpacity;
  uniform float uRadius;
  uniform float uWidth;
  uniform float uArcStart;
  uniform float uArcLength;
  uniform float uReveal;
  uniform float uDashCount;
  uniform float uDashDuty;
  uniform float uTickCount;
  uniform float uTickLength;
  uniform float uTickWidth;
  uniform float uMajorEvery;
  uniform float uMajorScale;
  uniform float uNodeCount;
  uniform float uNodeSize;
  uniform float uNodeDensity;
  uniform float uMeter;      // 1 for the voice meter ring
  uniform float uMeterValue; // 0..1 lit fraction
  uniform float uChase;      // 0..1 thinking chase amount
  uniform float uTime;
  uniform float uGain;
  uniform float uSeed;
  uniform float uRunners;
  uniform float uRunnerSpeed;
  uniform float uFlowPhase;
  uniform float uWaveAmp;
  uniform float uWavePhase;

  void main() {
    float r = length(vPos);
    float px = length(fwidth(vPos));
    float angle = atan(vPos.y, vPos.x);

    // Position along the arc, measured from its start.
    float rel = mod(angle - uArcStart, TAU);
    float arcLength = uArcLength * uReveal;
    if (rel > arcLength + 0.001) discard;
    float isFull = step(TAU - 0.001, arcLength);
    float endFade = smoothstep(0.0, 0.035, rel) * smoothstep(0.0, 0.035, arcLength - rel);
    endFade = mix(endFade, 1.0, isFull);

    float along = rel / TAU; // 0..1 around the full circle
    float pxAngular = px / max(r * TAU, 1e-4); // one pixel, in "turns"
    float dr = abs(r - uRadius);

    // Main line, optionally dashed.
    float solid = uWidth > 0.0 ? aaBand(dr, uWidth * 0.5, px) : 0.0;
    float line = solid;
    float segmentIndex = 0.0;
    if (uDashCount > 0.5) {
      float u = along * uDashCount;
      segmentIndex = floor(u);
      float f = fract(u);
      float fw = pxAngular * uDashCount;
      float dash = smoothstep(0.0, fw, f) * (1.0 - smoothstep(uDashDuty - fw, uDashDuty, f));
      line *= dash;
    }

    // Tick marks.
    float ticks = 0.0;
    if (uTickCount > 0.5) {
      float t = along * uTickCount;
      float index = floor(t + 0.5);
      float distanceAcross = abs(t - index) / uTickCount * TAU * r;
      float isMajor = 0.0;
      if (uMajorEvery > 0.5 && mod(index, uMajorEvery) < 0.5) isMajor = 1.0;
      float len = uTickLength * mix(1.0, uMajorScale, isMajor);
      float lo = min(uRadius, uRadius + len);
      float hi = max(uRadius, uRadius + len);
      float radial = smoothstep(lo - px, lo, r) * (1.0 - smoothstep(hi, hi + px, r));
      ticks = radial * aaBand(distanceAcross, uTickWidth * 0.5 * mix(1.0, 1.5, isMajor), px);
      ticks *= mix(0.7, 1.0, isMajor);
    }

    // Circuit nodes: small outlined rectangles sitting on the line.
    float nodes = 0.0;
    if (uNodeCount > 0.5) {
      float n = along * uNodeCount;
      float index = floor(n + 0.5);
      float present = step(1.0 - uNodeDensity, hash11(index * 7.13 + uSeed * 31.7));
      vec2 q = vec2(abs(n - index) / uNodeCount * TAU * r, dr);
      vec2 d = q - vec2(uNodeSize, uNodeSize * 0.42);
      float sdf = length(max(d, 0.0)) + min(max(d.x, d.y), 0.0);
      float outline = aaBand(abs(sdf), max(uWidth, 0.003) * 0.5, px);
      float fill = (1.0 - smoothstep(-px, px, sdf)) * 0.3;
      nodes = present * max(outline, fill);
    }

    float energy = max(max(line, ticks), nodes);

    // Voice meter / thinking chase.
    float hot = 0.0;
    if (uMeter > 0.5) {
      float segments = max(1.0, uDashCount * (uArcLength / TAU));
      float position = segmentIndex / segments;
      float lit = step(position, uMeterValue);
      float head = fract(uTime * 0.55);
      float trail = fract(head - position);
      float chase = exp(-trail * 7.0) * uChase;
      float flicker = step(0.965, hash11(segmentIndex * 3.7 + floor(uTime * 14.0)));
      energy *= mix(0.16, 1.0, max(max(lit, chase), flicker * 0.6));
      hot = max(lit * smoothstep(0.75, 1.0, uMeterValue), chase * 0.6);
    }

    // Light comets: ride the line (dashes included) with a soft halo that bridges the gaps,
    // so the light reads as travelling through the structure.
    float c = comet(along, uRunners, uFlowPhase, uRunnerSpeed, uSeed);
    float halo = aaBand(dr, max(uWidth, 0.003) * 2.2 + 0.004, px) * 0.35;
    float runner = c * (max(line, ticks * 0.7) * 2.4 + halo + nodes * 0.8);
    hot = max(hot, c);

    // Radial energy wave rolling outward through every ring.
    float wave = 1.0 + uWaveAmp * sin(uRadius * 7.0 - uWavePhase);

    energy = (energy * wave + runner) * endFade * uOpacity * uGain;
    vec3 colour = mix(uColor, uHot, clamp(hot, 0.0, 1.0));
    gl_FragColor = vec4(colour * energy, clamp(energy, 0.0, 1.0));
  }
`,Wm=`
  varying vec3 vLocal;
  varying vec3 vViewNormal;
  void main() {
    vLocal = position;
    vViewNormal = normalize(normalMatrix * normal);
    gl_Position = projectionMatrix * modelViewMatrix * vec4(position, 1.0);
  }
`,Xm=`
  precision highp float;
  ${Ci}

  varying vec3 vLocal;
  varying vec3 vViewNormal;

  uniform vec3 uColor;
  uniform vec3 uHot;
  uniform float uOpacity;
  uniform float uHeight;
  uniform float uArcStart;
  uniform float uArcLength;
  uniform float uReveal;
  uniform float uDashCount;
  uniform float uDashDuty;
  uniform float uRunners;
  uniform float uRunnerSpeed;
  uniform float uFlowPhase;
  uniform float uSeed;
  uniform float uGain;
  uniform float uWaveAmp;
  uniform float uWavePhase;
  uniform float uRadius;

  void main() {
    float angle = atan(vLocal.y, vLocal.x);
    float rel = mod(angle - uArcStart, TAU);
    float arcLength = uArcLength * uReveal;
    if (rel > arcLength + 0.001) discard;
    float along = rel / TAU;

    // 0 at the back rim, 1 at the front rim (the ring plane).
    float h = clamp(vLocal.z / uHeight + 0.5, 0.0, 1.0);
    float px = fwidth(h);
    float frontRim = 1.0 - smoothstep(0.0, max(px * 1.5, 0.04), 1.0 - h);
    float backRim = 1.0 - smoothstep(0.0, max(px * 1.5, 0.04), h);
    float fill = 0.04 + 0.22 * h * h * h;

    float dash = 1.0;
    if (uDashCount > 0.5) {
      float f = fract(along * uDashCount);
      float fw = fwidth(along * uDashCount);
      dash = smoothstep(0.0, fw, f) * (1.0 - smoothstep(uDashDuty - fw, uDashDuty, f));
    }

    // Walls are glass: brightest where seen at a grazing angle, nearly invisible face-on.
    float grazing = 1.0 - abs(vViewNormal.z);
    float body = (frontRim * 0.9 + backRim * 0.5 + fill * (0.4 + grazing)) * dash;

    float c = comet(along, uRunners, uFlowPhase, uRunnerSpeed, uSeed);
    float wave = 1.0 + uWaveAmp * sin(uRadius * 7.0 - uWavePhase);

    float energy = (body * wave + c * (frontRim * 2.0 + fill * 2.5)) * uOpacity * uGain;
    vec3 colour = mix(uColor, uHot, clamp(c, 0.0, 1.0));
    gl_FragColor = vec4(colour * energy, clamp(energy, 0.0, 1.0));
  }
`,qm=`
  ${Ci}

  attribute vec4 aBlock; // angle, radius, arc, thickness
  attribute vec4 aMeta;  // row, seed, z, kind
  attribute float aDepth;

  uniform sampler2D uSpectrum;
  uniform float uTime;
  uniform float uRotation;
  uniform float uReactivity;
  uniform float uLevel;
  uniform float uFocus;
  uniform float uBoot;
  uniform float uRowCount;
  uniform float uPointerAngle;
  uniform float uPointerNear;
  uniform float uWaveAmp;
  uniform float uWavePhase;

  varying vec2 vUv;
  varying float vSeed;
  varying float vEnergy;
  varying float vKind;
  varying float vVisible;
  varying float vFace;
  varying float vDepthT;
  varying float vWave;

  void main() {
    float worldAngle = aBlock.x + uRotation;
    // Mirror around the vertical axis: 0 at 12 o'clock, 1 at 6 o'clock.
    float fromTop = abs(atan(sin(worldAngle - PI * 0.5), cos(worldAngle - PI * 0.5))) / PI;
    float spectrum = texture2D(uSpectrum, vec2(0.015 + fromTop * 0.97, 0.5)).r;

    // Blocks under the pointer lift toward it.
    float toPointer = atan(sin(worldAngle - uPointerAngle), cos(worldAngle - uPointerAngle));
    float near = exp(-toPointer * toPointer * 30.0) * uPointerNear;

    float drive = spectrum * uReactivity;
    float rowOut = aMeta.x / max(1.0, uRowCount - 1.0); // 0 inner .. 1 outer
    float push = (drive + near * 0.4) * (0.02 + 0.09 * rowOut);
    float jitter = (hash11(aMeta.y * 91.7 + floor(uTime * 9.0)) - 0.5) * 0.008 * uLevel;

    float thickness = aBlock.w * (1.0 + drive * 0.7);
    float radius = (aBlock.y + push + jitter) * uFocus + position.y * thickness;
    // Minus keeps the box right-handed after the polar mapping, so front-face culling holds.
    float angle = aBlock.x - position.x * aBlock.z;
    // Extrusion toward the camera: the voice raises the reactor into a 3D equaliser.
    float depth = aDepth * (1.0 + drive * 2.8 + near * 2.2) * (0.3 + 0.7 * uBoot);
    float z = aMeta.z + (position.z + 0.5) * depth;

    // Boot: blocks are drawn in as a sweep that starts at 12 o'clock and runs clockwise.
    float sweep = mod(PI * 0.5 - aBlock.x, TAU) / TAU;
    vVisible = smoothstep(sweep, sweep + 0.06, uBoot * 1.06);

    vec3 p = vec3(cos(angle) * radius, sin(angle) * radius, z);
    vUv = uv;
    vSeed = aMeta.y;
    vEnergy = clamp(drive + near * 0.5, 0.0, 1.6);
    vKind = aMeta.w;
    vFace = abs(normal.z);
    vDepthT = position.z + 0.5;
    vWave = 1.0 + uWaveAmp * sin(aBlock.y * 7.0 - uWavePhase);
    gl_Position = projectionMatrix * modelViewMatrix * vec4(p, 1.0);
  }
`,Ym=`
  precision highp float;
  ${Ci}

  uniform vec3 uPrimary;
  uniform vec3 uHot;
  uniform vec3 uAlert;
  uniform float uTime;
  uniform float uGain;

  varying vec2 vUv;
  varying float vSeed;
  varying float vEnergy;
  varying float vKind;
  varying float vVisible;
  varying float vFace;
  varying float vDepthT;
  varying float vWave;

  void main() {
    // Edge anti-aliasing in UV space.
    vec2 fw = fwidth(vUv) * 1.25;
    vec2 edge = smoothstep(vec2(0.0), fw, vUv) * smoothstep(vec2(0.0), fw, 1.0 - vUv);
    float coverage = edge.x * edge.y;

    // Box edges glow like a hologram wireframe.
    float rim = max(abs(vUv.x - 0.5), abs(vUv.y - 0.5)) * 2.0;
    float edges = smoothstep(0.62, 1.0, rim);

    float body;
    if (vFace > 0.5) {
      // Front/back faces: data cells that re-roll at a per-block rate.
      vec2 cell = floor(vUv * vec2(9.0, 3.0));
      float rate = 5.0 + vSeed * 11.0;
      float data = hash21(cell + vSeed * 17.0 + floor(uTime * rate));
      body = mix(0.62, 1.0, data) * (0.8 + 0.35 * edges);
    } else {
      // Sides: dimmer, fading toward the back so the depth reads as light falling off.
      body = (0.06 + 0.26 * vDepthT * vDepthT) * (0.5 + 0.9 * edges);
    }

    float flicker = 0.8 + 0.2 * sin(uTime * (2.5 + vSeed * 7.0) + vSeed * 40.0);
    float spark = step(0.985, hash11(vSeed * 91.0 + floor(uTime * 4.0)));
    float hot = clamp(smoothstep(0.7, 1.25, vEnergy) + spark, 0.0, 1.0);

    vec3 colour = mix(uPrimary, uHot, hot * 0.6);
    colour = mix(colour, uAlert, vKind);

    float energy = body * flicker * vWave * (0.95 + vEnergy * 0.85 + spark * 1.5) * uGain;
    energy *= coverage * vVisible * mix(1.0, 0.8, vKind);
    gl_FragColor = vec4(colour * energy, clamp(energy, 0.0, 1.0));
  }
`,Zm=`
  attribute float aSeed;
  uniform float uTime;
  uniform float uRadius;
  uniform float uSize;
  uniform float uPixelRatio;
  uniform float uDistance;
  uniform float uLevel;
  uniform float uReveal;
  varying float vAlpha;
  void main() {
    vec3 p = position * uRadius * (1.0 + uLevel * 0.06);
    vec4 mv = modelViewMatrix * vec4(p, 1.0);
    gl_Position = projectionMatrix * mv;
    // Points on the near hemisphere are brighter: depth you can read without moving.
    float facing = normalize(mat3(modelViewMatrix) * position).z * 0.5 + 0.5;
    // A scan band sweeping pole to pole.
    float scan = exp(-pow((position.y - sin(uTime * 0.55)) * 7.0, 2.0));
    float twinkle = 0.75 + 0.25 * sin(uTime * 2.0 + aSeed * 50.0);
    // Revealed from the equator outward.
    float reveal = smoothstep(abs(position.y) - 0.1, abs(position.y), uReveal * 1.1);
    gl_PointSize = uSize * uPixelRatio * (uDistance / max(-mv.z, 0.1)) * (0.8 + scan * 0.6);
    vAlpha = (0.12 + 0.88 * facing * facing) * twinkle * (1.0 + scan * 1.8 + uLevel * 0.8) * reveal;
  }
`,jm=`
  precision highp float;
  uniform vec3 uColor;
  uniform float uOpacity;
  varying float vAlpha;
  void main() {
    float d = length(gl_PointCoord - 0.5);
    float core = 1.0 - smoothstep(0.15, 0.5, d);
    float energy = core * vAlpha * uOpacity;
    gl_FragColor = vec4(uColor * energy, clamp(energy, 0.0, 1.0));
  }
`,Km=qh,$m=`
  precision highp float;
  ${Ci}

  varying vec2 vPos;

  uniform vec3 uPrimary;
  uniform vec3 uSecondary;
  uniform vec3 uHot;
  uniform float uTime;
  uniform float uCore;
  uniform float uSweep;
  uniform float uSweepAngle;
  uniform float uHover;
  uniform float uLevel;
  uniform float uWaveAmp;
  uniform float uWavePhase;
  uniform vec4 uWaves[4]; // radius, strength, width, unused

  void main() {
    float r = length(vPos);
    float angle = atan(vPos.y, vPos.x);
    vec3 colour = vec3(0.0);

    // Core halo: a tight hot point, a small corona and a faint wide falloff. Kept small on
    // purpose: the reference reads as a dark chamber with a single bright dot in it.
    float halo = exp(-r * r * 420.0) * 1.1 + exp(-r * r * 45.0) * 0.2 + exp(-r * r * 5.0) * 0.03;
    colour += mix(uPrimary, uHot, exp(-r * r * 900.0)) * halo * uCore;

    // Faint glass tint inside the reactor.
    float glass = (1.0 - smoothstep(0.55, 0.78, r)) * (0.018 + uLevel * 0.04);
    colour += uSecondary * glass;

    // Energy field under the reactor band, breathing with the radial wave.
    float wave = 1.0 + uWaveAmp * sin(0.89 * 7.0 - uWavePhase);
    float field = exp(-pow((r - 0.89) / 0.075, 2.0));
    colour += uPrimary * field * (0.07 + uLevel * 0.14) * wave;

    // Radar sweep: bright head, exponential trail behind it.
    if (uSweep > 0.001) {
      float behind = mod(uSweepAngle - angle, TAU);
      // Confined to the inner chamber: a radar scope inside the reactor, not a searchlight.
      float band = smoothstep(0.12, 0.16, r) * (1.0 - smoothstep(0.7, 0.75, r));
      float trail = exp(-behind * 3.2) * 0.2;
      float head = exp(-behind * 140.0) * 1.1;
      float rings = 0.82 + 0.18 * sin(r * 140.0);
      colour += uPrimary * band * (trail * rings + head) * uSweep;
    }

    // Shockwaves.
    for (int i = 0; i < 4; i++) {
      vec4 shock = uWaves[i];
      if (shock.y > 0.001) {
        float d = (r - shock.x) / shock.z;
        // Sharp leading edge, soft trailing wake, faded out as it leaves the HUD.
        float ring = (d > 0.0 ? exp(-d * d * 4.0) : exp(-d * d * 0.6)) * shock.y;
        float fade = 1.0 - smoothstep(1.6, 3.4, shock.x);
        colour += mix(uPrimary, uHot, 0.25) * ring * fade;
      }
    }

    // Hover highlight over the reactor ring.
    float hoverBand = exp(-pow((r - 0.89) / 0.09, 2.0));
    colour += uPrimary * hoverBand * uHover * 0.22;

    float energy = max(max(colour.r, colour.g), colour.b);
    gl_FragColor = vec4(colour, clamp(energy, 0.0, 1.0));
  }
`,Jm=`
  varying vec3 vNormal;
  varying vec3 vView;
  void main() {
    vec4 mv = modelViewMatrix * vec4(position, 1.0);
    vNormal = normalize(normalMatrix * normal);
    vView = normalize(-mv.xyz);
    gl_Position = projectionMatrix * mv;
  }
`,Qm=`
  precision highp float;
  uniform vec3 uPrimary;
  uniform vec3 uHot;
  uniform float uCore;
  varying vec3 vNormal;
  varying vec3 vView;
  void main() {
    float facing = clamp(dot(normalize(vNormal), normalize(vView)), 0.0, 1.0);
    float rim = pow(1.0 - facing, 2.0);
    vec3 colour = mix(uHot, uPrimary, rim) * (0.85 + rim * 1.1) * uCore;
    float energy = max(max(colour.r, colour.g), colour.b);
    gl_FragColor = vec4(colour, clamp(energy, 0.0, 1.0));
  }
`;var sC=`
  precision highp float;
  ${Ci}

  uniform vec3 uColor;
  uniform vec3 uPulseColor;
  uniform float uTime;
  uniform float uFlow;      // +1 outward (speaking), -1 inward (listening)
  uniform float uFlowPhase; // integrated on the CPU so speed changes never jump the pulses
  uniform float uPulse;
  uniform float uOpacity;
  uniform float uReveal;
  uniform float uWaveAmp;
  uniform float uWavePhase;

  varying float vDist;
  varying float vSide;
  varying vec4 vTrace;
  varying float vRadius;

  void main() {
    float len = vTrace.x;
    float seed = vTrace.y;
    float boost = vTrace.z;

    // vSide is the world-space offset from the centre line; the ribbon is wider than the line
    // so a one-pixel trace never loses fragments to rasterisation.
    float across = aaBand(abs(vSide), vTrace.w, fwidth(vSide));
    float glow = aaBand(abs(vSide), vTrace.w * 3.0, fwidth(vSide)) * 0.25;

    // Drawn in from the ring outward during boot.
    float reveal = 1.0 - smoothstep(uReveal * (len + 0.2) - 0.2, uReveal * (len + 0.2), vDist);

    float base = 0.24 * smoothstep(0.0, 0.06, vDist);

    // Pulses: a sharp head with an exponential tail behind it.
    float s = uFlow >= 0.0 ? vDist : len - vDist;
    float phase = uFlowPhase * (0.45 + seed * 0.55);
    float period = len + 0.8;
    float head = mod(phase + seed * period, period) - 0.4;
    float d = head - s;
    float pulse = d > 0.0 ? exp(-d * 9.0) : exp(d * 70.0);
    // Second, offset pulse on longer traces.
    float head2 = mod(phase + (seed + 0.5) * period, period) - 0.4;
    float d2 = head2 - s;
    pulse = max(pulse, (d2 > 0.0 ? exp(-d2 * 9.0) : exp(d2 * 70.0)) * step(1.0, len));

    float wave = 1.0 + uWaveAmp * sin(vRadius * 7.0 - uWavePhase);
    float energy = (base * uOpacity * wave * across + pulse * uPulse * (across + glow)) * boost * reveal;
    vec3 colour = mix(uColor, uPulseColor, clamp(pulse * uPulse, 0.0, 1.0));
    gl_FragColor = vec4(colour * energy, clamp(energy, 0.0, 1.0));
  }
`;var rC=`
  precision highp float;
  ${Ci}
  uniform vec3 uColor;
  uniform float uTime;
  uniform float uOpacity;
  uniform float uReveal;
  varying vec2 vUv;
  varying float vSeed;
  void main() {
    vec2 q = abs(vUv - 0.5) * 2.0;
    float sdf = max(q.x, q.y);
    float px = fwidth(sdf);
    float outline = 1.0 - smoothstep(0.16, 0.16 + px * 1.5, abs(sdf - 0.78));
    float centre = 1.0 - smoothstep(0.28, 0.28 + px * 1.5, sdf);
    // Smooth blink rather than an on/off step: it breathes instead of strobing.
    float blink = 0.55 + 0.45 * smoothstep(-0.4, 0.4, sin(uTime * (1.5 + vSeed * 3.0) + vSeed * 40.0));
    float energy = (outline * 0.55 + centre * blink * 0.7) * uOpacity * uReveal;
    gl_FragColor = vec4(uColor * energy, clamp(energy, 0.0, 1.0));
  }
`,os=`
  varying vec2 vUv;
  void main() {
    vUv = uv;
    gl_Position = projectionMatrix * modelViewMatrix * vec4(position, 1.0);
  }
`,eg=`
  precision highp float;
  uniform vec3 uColor;
  uniform vec3 uHot;
  uniform float uShape; // 0 bracket, 1 square, 2 caret
  uniform float uOpacity;
  uniform float uTime;
  uniform float uLevel;
  varying vec2 vUv;
  void main() {
    vec2 p = vUv - 0.5;
    float energy = 0.0;
    float hot = 0.0;
    if (uShape < 0.5) {
      // Bracket box with a hot centre slot.
      vec2 q = abs(p) * 2.0;
      float box = max(q.x, q.y);
      float px = fwidth(box);
      float outline = 1.0 - smoothstep(0.08, 0.08 + px * 1.5, abs(box - 0.86));
      // Open the long sides in the middle so it reads as brackets, not a box.
      outline *= step(0.42, q.x);
      float slot = (1.0 - smoothstep(0.22, 0.3, q.x)) * (1.0 - smoothstep(0.32, 0.42, q.y));
      energy = outline * 0.9 + slot * (1.6 + uLevel * 2.0);
      hot = slot;
    } else if (uShape < 1.5) {
      vec2 q = abs(p) * 2.0;
      float box = max(q.x, q.y);
      float px = fwidth(box);
      energy = (1.0 - smoothstep(0.8, 0.8 + px * 1.5, box)) * (1.4 + 0.4 * sin(uTime * 3.0));
      hot = 1.0;
    } else {
      // Caret pointing down (+y is outward before rotation).
      float y = p.y + 0.5;
      float halfWidth = y * 0.5;
      float d = abs(p.x) - halfWidth;
      float px = fwidth(d);
      float fill = (1.0 - smoothstep(0.0, px * 1.5, d)) * step(0.0, y) * step(y, 1.0);
      energy = fill * 1.1;
    }
    energy *= uOpacity;
    vec3 colour = mix(uColor, uHot, clamp(hot, 0.0, 1.0));
    gl_FragColor = vec4(colour * energy, clamp(energy, 0.0, 1.0));
  }
`,tg=`
  precision highp float;
  ${Ci}
  uniform vec3 uColor;
  uniform float uPlaneHeight;
  uniform float uLineHalf;
  uniform float uOpacity;
  uniform float uHalfLength;
  uniform float uReveal;
  uniform float uTime;
  varying vec2 vUv;
  void main() {
    float x = abs((vUv.x - 0.5) * 2.0 * uHalfLength);
    float across = abs(vUv.y - 0.5) * uPlaneHeight;
    float line = aaBand(across, uLineHalf, fwidth(across));

    float gapCore = smoothstep(0.09, 0.12, x);
    float inside = 1.0 - smoothstep(0.72, 0.76, x);
    float outside = smoothstep(1.08, 1.14, x) * (1.0 - smoothstep(1.3, uHalfLength, x));
    // Outer dashes march outward, like data leaving the core.
    float f = fract(x * 7.0 - uTime * 0.9);
    float fw = fwidth(x * 7.0);
    float march = smoothstep(0.45 - fw, 0.45, f) * (1.0 - smoothstep(1.0 - fw, 1.0, f));
    float dashes = mix(1.0, march, step(2.1, x));
    float energy = (inside * 0.3 + outside * 0.22 * dashes) * gapCore;
    energy *= line * uOpacity * step(x, uReveal * uHalfLength);
    gl_FragColor = vec4(uColor * energy, clamp(energy, 0.0, 1.0));
  }
`,ig=`
  precision highp float;
  ${Ci}
  uniform sampler2D uMap;
  uniform vec3 uColor;
  uniform vec3 uHot;
  uniform float uOpacity;
  uniform float uTime;
  varying vec2 vUv;
  void main() {
    vec4 texel = texture2D(uMap, vUv);
    // Red carries body text, green carries highlighted text (drawn hotter).
    float body = texel.r;
    float hot = texel.g;
    // A slow refresh shimmer rather than texel-frequency scanlines (those alias on 1x screens).
    float shimmer = 0.93 + 0.07 * sin(uTime * 2.3 - vUv.y * 5.0);
    float energy = (body * 1.25 + hot * 2.2) * shimmer * uOpacity;
    vec3 colour = mix(uColor, uHot, clamp(hot, 0.0, 1.0) * 0.7);
    gl_FragColor = vec4(colour * energy, clamp(energy, 0.0, 1.0));
  }
`,ng=`
  attribute vec4 aDust; // radius, angle, z, seed
  attribute float aKind;
  attribute float aStream;
  uniform float uTime;
  uniform float uSpeed;
  uniform float uSize;
  uniform float uPixelRatio;
  uniform float uLevel;
  uniform float uDistance;
  uniform float uStreamPhase;
  uniform vec2 uPointer;
  uniform float uPointerAmt;
  varying float vAlpha;
  varying float vKind;
  void main() {
    float seed = aDust.w;
    vec3 p;
    float life = 1.0;
    if (aStream > 0.5) {
      // Spiral current: born on the reactor, carried out along a log spiral (or drawn in when
      // the phase runs backwards while listening), fading at both ends of its path.
      float u = fract(seed * 7.31 + uStreamPhase * (0.35 + seed * 0.65));
      float radius = mix(0.95, 4.8, u);
      float angle = aDust.y + u * 2.4 + uTime * 0.03;
      p = vec3(cos(angle) * radius, sin(angle) * radius, aDust.z * u);
      life = sin(u * 3.14159265);
    } else {
      float radius = aDust.x;
      float angle = aDust.y + uTime * uSpeed * (0.015 + 0.05 / (0.5 + radius));
      radius *= 1.0 + 0.015 * sin(uTime * 0.23 + seed * 31.0);
      p = vec3(cos(angle) * radius, sin(angle) * radius, aDust.z);
    }

    // Gentle turbulence so nothing moves on rails.
    p += 0.07 * vec3(
      sin(uTime * 0.61 + seed * 13.0 + p.y * 1.3),
      cos(uTime * 0.53 + seed * 7.0 + p.x * 1.1),
      sin(uTime * 0.47 + seed * 3.0)
    );

    // Pointer vortex: particles part around the cursor and swirl past it.
    vec2 d = p.xy - uPointer;
    float influence = exp(-dot(d, d) / 0.5) * uPointerAmt;
    vec2 dir = d / max(length(d), 1e-3);
    p.xy += dir * influence * 0.3 + vec2(-dir.y, dir.x) * influence * 0.45;

    // The voice pushes the dust off the reactor rim.
    float rr = length(p.xy);
    p.xy *= 1.0 + uLevel * 0.09 * exp(-pow(rr - 1.0, 2.0) * 3.0);

    vec4 mv = modelViewMatrix * vec4(p, 1.0);
    gl_Position = projectionMatrix * mv;
    float twinkle = 0.5 + 0.5 * sin(uTime * (0.8 + seed * 3.2) + seed * 60.0);
    float size = uSize * (0.45 + seed * 1.3) * (1.0 + aKind * 0.4) * (1.0 + influence * 0.8);
    gl_PointSize = size * uPixelRatio * (uDistance / max(-mv.z, 0.1));
    float fadeNear = smoothstep(0.3, 1.2, length(p.xy));
    vAlpha = (0.18 + 0.82 * twinkle * twinkle) * (0.5 + uLevel * 0.9 + influence * 1.4) * fadeNear * life;
    vKind = aKind;
  }
`,sg=`
  attribute vec4 aDust; // x, y, z, seed
  attribute float aKind;
  uniform float uTime;
  uniform float uSize;
  uniform float uPixelRatio;
  uniform float uLevel;
  uniform float uDistance;
  varying float vAlpha;
  varying float vKind;
  void main() {
    vec3 p = aDust.xyz;
    p.x += sin(uTime * 0.07 + aDust.w * 20.0) * 0.18;
    p.y += sin(uTime * 0.05 + aDust.w * 11.0) * 0.1;
    vec4 mv = modelViewMatrix * vec4(p, 1.0);
    gl_Position = projectionMatrix * mv;
    gl_PointSize = uSize * (0.35 + aDust.w * 0.65) * uPixelRatio * (uDistance / max(-mv.z, 0.1));
    float breathe = 0.65 + 0.35 * sin(uTime * (0.3 + aDust.w * 0.5) + aDust.w * 9.0);
    vAlpha = (0.02 + aDust.w * 0.045) * breathe * (1.0 + uLevel * 0.6);
    vKind = aKind;
  }
`,rg=`
  precision highp float;
  uniform vec3 uColor;
  uniform vec3 uAlert;
  uniform float uOpacity;
  varying float vAlpha;
  varying float vKind;
  void main() {
    float d = length(gl_PointCoord - 0.5);
    float core = 1.0 - smoothstep(0.0, 0.5, d);
    core *= core;
    float energy = core * vAlpha * uOpacity;
    vec3 colour = mix(uColor, uAlert, vKind);
    gl_FragColor = vec4(colour * energy, clamp(energy, 0.0, 1.0));
  }
`,og=`
  precision highp float;
  uniform vec3 uColor;
  uniform vec3 uAlert;
  uniform float uOpacity;
  varying float vAlpha;
  varying float vKind;
  void main() {
    float d = length(gl_PointCoord - 0.5);
    // Lens bokeh: flat disc with a slightly brighter rim.
    float disc = 1.0 - smoothstep(0.44, 0.5, d);
    float rim = smoothstep(0.3, 0.47, d) * 0.5 + 0.5;
    float energy = disc * rim * vAlpha * uOpacity;
    vec3 colour = mix(uColor, uAlert, vKind);
    gl_FragColor = vec4(colour * energy, clamp(energy, 0.0, 1.0));
  }
`,ag=`
  attribute float aLife; // 1 at birth -> 0 at death
  uniform float uSize;
  uniform float uPixelRatio;
  uniform float uDistance;
  varying float vLife;
  void main() {
    vec4 mv = modelViewMatrix * vec4(position, 1.0);
    gl_Position = projectionMatrix * mv;
    gl_PointSize = aLife > 0.0 ? uSize * (0.5 + aLife) * uPixelRatio * (uDistance / max(-mv.z, 0.1)) : 0.0;
    vLife = aLife;
  }
`,lg=`
  precision highp float;
  uniform vec3 uColor;
  uniform vec3 uHot;
  varying float vLife;
  void main() {
    if (vLife <= 0.0) discard;
    float d = length(gl_PointCoord - 0.5);
    float core = 1.0 - smoothstep(0.0, 0.5, d);
    float energy = core * core * vLife * 2.2;
    vec3 colour = mix(uColor, uHot, vLife);
    gl_FragColor = vec4(colour * energy, clamp(energy, 0.0, 1.0));
  }
`,cg=`
  precision highp float;
  ${Ci}
  uniform sampler2D uMap;
  uniform vec3 uColor;
  uniform vec3 uHot;
  uniform float uOpacity;
  uniform float uTime;
  uniform float uAspect; // width / height
  uniform float uHover;
  uniform float uFlash;
  uniform float uReveal;
  uniform float uSeed;
  varying vec2 vUv;
  void main() {
    vec4 texel = texture2D(uMap, vUv);
    float body = texel.r;
    float hot = texel.g;

    // Distance to the nearest edge, in units of panel height, so the frame has the same
    // weight on a wide panel as on a slim one.
    vec2 d = (0.5 - abs(vUv - 0.5)) * vec2(uAspect, 1.0);
    float edge = min(d.x, d.y);
    float px = fwidth(edge);
    float inset = 0.03;
    float border = aaBand(abs(edge - inset), 0.0028, px);
    // Corner brackets: the frame thickens where both edges are close, and reaches further
    // along the sides while the pointer is over the panel.
    float reach = inset + 0.15 + uHover * 0.1;
    float corner = 1.0 - step(reach, max(d.x, d.y));
    float bracket = aaBand(abs(edge - inset), 0.009, px) * corner;
    float inside = smoothstep(inset - px, inset + px, edge);

    // Boot: the panel opens from its centre line.
    float wipe = 1.0 - smoothstep(uReveal, uReveal + 0.02, abs(vUv.y - 0.5) * 2.0);

    float glass = (0.022 + uHover * 0.045) * (0.55 + 0.45 * vUv.y);
    // One slow refresh band per panel, far wider than a pixel.
    float scan = exp(-pow((fract(vUv.y * 0.7 - uTime * 0.11 + uSeed) - 0.5) * 16.0, 2.0)) * (0.04 + uHover * 0.05);
    float shimmer = 0.93 + 0.07 * sin(uTime * 2.3 - vUv.y * 5.0 + uSeed * 6.0);

    float text = (body * 1.2 + hot * 2.2) * shimmer;
    float frame = border * 0.42 + bracket * (1.0 + uHover * 0.9);
    float energy = (text + glass + scan) * inside + frame;
    energy *= (1.0 + uFlash * 1.4 + uHover * 0.25) * uOpacity * wipe;
    vec3 colour = mix(uColor, uHot, clamp(hot * 0.7 + bracket * 0.35 + uFlash * 0.3, 0.0, 1.0));
    gl_FragColor = vec4(colour * energy, clamp(energy, 0.0, 1.0));
  }
`,hg=`
  varying vec2 vPlane;
  void main() {
    vPlane = position.xy;
    gl_Position = projectionMatrix * modelViewMatrix * vec4(position, 1.0);
  }
`,ug=`
  precision highp float;
  ${Ci}
  uniform vec3 uColor;
  uniform vec3 uHot;
  uniform float uOpacity;
  uniform float uLevel;
  uniform float uWavePhase;
  uniform vec2 uExtent; // half-size of the plane
  uniform vec2 uCentre; // point of the plane directly under the reactor
  uniform float uPointerX;
  uniform float uPointerAmt;
  uniform vec4 uWaves[4]; // radius, strength, width, unused
  varying vec2 vPlane;

  // Anti-aliased grid lines. A cell that shrinks toward a few pixels dissolves instead of
  // aliasing into moir\xE9, which is what happens to every grid at its horizon.
  float gridLines(vec2 p, float density) {
    vec2 g = p * density;
    vec2 w = max(fwidth(g), vec2(1e-5));
    vec2 a = abs(fract(g - 0.5) - 0.5) / w;
    float line = 1.0 - min(min(a.x, a.y), 1.0);
    return line * (1.0 - smoothstep(0.18, 0.5, max(w.x, w.y)));
  }

  void main() {
    vec2 rel = vPlane - uCentre;
    float r = length(rel);
    float minor = gridLines(vPlane, 4.0);
    float major = gridLines(vPlane, 1.0);

    // No hard border: the plane fades toward its far edge and its sides.
    vec2 e = abs(vPlane) / uExtent;
    float fade = (1.0 - smoothstep(0.45, 1.0, e.x)) * (1.0 - smoothstep(0.35, 1.0, e.y));

    // The shared radial wave rolls outward along the floor, and each syllable's shockwave
    // continues from the reactor onto it.
    float roll = exp(-pow((fract(r * 0.33 - uWavePhase * 0.07) - 0.5) * 6.0, 2.0));
    float shock = 0.0;
    for (int i = 0; i < 4; i++) {
      vec4 wave = uWaves[i];
      shock += wave.y * exp(-pow((r - wave.x * 1.5) / (wave.z * 5.0 + 0.1), 2.0));
    }
    float pointer = uPointerAmt * exp(-pow((vPlane.x - uPointerX) * 1.3, 2.0));

    float lines = minor * 0.2 + major * 0.5;
    float energy = lines * (0.3 + roll * (0.45 + uLevel * 2.2) + shock * 2.4 + pointer * 0.55);
    // Pool of light where the reactor's projection lands.
    energy += exp(-r * r * 0.7) * (0.03 + uLevel * 0.12);
    energy *= fade * uOpacity;
    vec3 colour = mix(uColor, uHot, clamp(shock + roll * uLevel * 1.5, 0.0, 1.0) * 0.6);
    gl_FragColor = vec4(colour * energy, clamp(energy, 0.0, 1.0));
  }
`,dg=`
  uniform float uSwell;
  varying float vFacing;
  void main() {
    // Edges of a solid centred on the origin: the vertex direction is its own normal.
    vFacing = normalize(normalMatrix * normalize(position)).z;
    gl_Position = projectionMatrix * modelViewMatrix * vec4(position * (1.0 + uSwell), 1.0);
  }
`,fg=`
  precision highp float;
  uniform vec3 uColor;
  uniform vec3 uHot;
  uniform float uOpacity;
  uniform float uHeat;
  varying float vFacing;
  void main() {
    // Edges on the far side dim, so the wireframe reads as a solid turning in space rather
    // than as a flat tangle of lines.
    float facing = 0.22 + 0.78 * smoothstep(-0.5, 0.7, vFacing);
    float energy = uOpacity * facing;
    gl_FragColor = vec4(mix(uColor, uHot, clamp(uHeat, 0.0, 1.0)) * energy, clamp(energy, 0.0, 1.0));
  }
`,pg=`
  precision highp float;
  ${Ci}
  uniform vec3 uColor;
  uniform vec3 uHot;
  uniform float uOpacity;
  uniform float uTime;
  uniform float uPress;
  uniform float uPing; // 1 at the click, decays to 0
  uniform float uOver; // over something interactive
  varying vec2 vUv;
  void main() {
    vec2 p = (vUv - 0.5) * 2.0;
    float r = length(p);
    float angle = atan(p.y, p.x);
    float px = fwidth(r);

    float ringRadius = mix(0.3, 0.2, uPress) + uOver * 0.09;
    float ring = aaBand(abs(r - ringRadius), 0.011, px);
    // Three arcs orbiting the ring; they close up while a button is held.
    float turn = fract((angle + uTime * (1.2 + uOver * 2.0)) / TAU * 3.0);
    float arcs = aaBand(abs(r - (ringRadius + 0.11)), 0.009, px) * step(mix(0.55, 0.15, uPress), turn);
    // Four axis ticks.
    float off = abs(fract(angle / TAU * 4.0 + 0.5) - 0.5) * (TAU / 4.0) * r;
    float ticks = aaBand(off, 0.009, fwidth(off)) * step(ringRadius + 0.19, r) * step(r, ringRadius + 0.3);
    float dotCore = 1.0 - smoothstep(0.03, 0.03 + px * 1.5, r);
    // Click ping: a ring that expands to the edge of the quad and fades.
    float ping = aaBand(abs(r - (1.0 - uPing) * 0.94), 0.006 + 0.03 * uPing, px) * uPing * step(0.001, uPing);

    float energy = (ring * 0.85 + arcs * 0.65 + ticks * 0.55 + dotCore * 1.5 + ping * 1.8) * uOpacity;
    vec3 colour = mix(uColor, uHot, clamp(dotCore + ping + uPress * 0.5 + uOver * 0.3, 0.0, 1.0));
    gl_FragColor = vec4(colour * energy, clamp(energy, 0.0, 1.0));
  }
`,mg=`
  varying vec2 vUv;
  void main() {
    vUv = uv;
    // Clip-space quad at the far plane: ignores the camera entirely.
    gl_Position = vec4(position.xy * 2.0, 0.9999, 1.0);
  }
`,gg=`
  precision highp float;
  ${Ci}
  uniform vec3 uBase;
  uniform vec3 uGlow;
  uniform vec3 uSecondary;
  uniform vec2 uResolution;
  uniform vec2 uCenter; // HUD centre in UV
  uniform float uTime;
  uniform float uLevel;
  varying vec2 vUv;
  void main() {
    vec2 aspect = vec2(uResolution.x / max(uResolution.y, 1.0), 1.0);
    vec2 p = (vUv - uCenter) * aspect;
    float r = length(p);
    vec3 colour = uBase;
    colour += uGlow * (exp(-r * r * 1.4) * 0.4 + exp(-r * r * 7.0) * 0.1) * (1.0 + uLevel * 0.35);
    colour += uGlow * 0.3 * exp(-pow((vUv.y - 0.12) * 4.0, 2.0)); // low horizon haze
    // Edge falloff.
    colour *= mix(0.55, 1.0, 1.0 - smoothstep(0.25, 1.25, r));
    // Ordered dither (sub-LSB) so the dark gradient never bands into visible steps.
    colour += (hash21(gl_FragCoord.xy) - 0.5) / 255.0;
    gl_FragColor = vec4(colour, 1.0);
  }
`,vg={uniforms:{tDiffuse:{value:null},uTime:{value:0},uResolution:{value:new oe(1,1)},uAberration:{value:4e-4},uGrain:{value:0},uVignette:{value:.35},uGlitch:{value:0},uFlicker:{value:1},uAlert:{value:new L(1,.24,.43)},uAlertMix:{value:0}},vertexShader:`
    varying vec2 vUv;
    void main() {
      vUv = uv;
      gl_Position = projectionMatrix * modelViewMatrix * vec4(position, 1.0);
    }
  `,fragmentShader:`
    precision highp float;
    ${Ci}
    uniform sampler2D tDiffuse;
    uniform float uTime;
    uniform vec2 uResolution;
    uniform float uAberration;
    uniform float uGrain;
    uniform float uVignette;
    uniform float uGlitch;
    uniform float uFlicker;
    uniform vec3 uAlert;
    uniform float uAlertMix;
    varying vec2 vUv;

    void main() {
      vec2 uv = vUv;

      // Glitch: displace a few horizontal slices sideways for a handful of frames.
      if (uGlitch > 0.001) {
        float slice = floor(uv.y * 28.0) + floor(uTime * 24.0) * 7.0;
        float pick = hash11(slice);
        if (pick < uGlitch * 0.4) {
          uv.x += (hash11(slice + 3.1) - 0.5) * 0.07 * uGlitch;
        }
      }

      vec2 centred = uv - 0.5;
      float dist = length(centred);
      vec4 base = texture2D(tDiffuse, uv);
      vec3 colour = base.rgb;
      // Chromatic aberration only toward the edges and on glitches: the centre stays sharp.
      if (uAberration > 0.00001) {
        vec2 shift = centred * uAberration * dist * 2.4 * (1.0 + uGlitch * 6.0);
        colour.r = texture2D(tDiffuse, uv + shift).r;
        colour.b = texture2D(tDiffuse, uv - shift).b;
      }

      // Slow rolling refresh band, far wider than a pixel.
      float roll = exp(-pow((fract(uv.y - uTime * 0.05) - 0.5) * 18.0, 2.0));
      colour *= 1.0 + roll * 0.035;

      if (uGrain > 0.0) colour += (hash21(uv * uResolution + fract(uTime) * 100.0) - 0.5) * uGrain;
      colour *= mix(1.0, 1.0 - smoothstep(0.3, 0.95, dist), uVignette);
      colour *= uFlicker;
      // Alert tint: the whole interface leans toward the alert colour, keeping its luminance
      // structure, for the moment an error or warning is signalled.
      float luma = dot(colour, vec3(0.299, 0.587, 0.114));
      colour = mix(colour, uAlert * luma * 1.7, uAlertMix);

      gl_FragColor = vec4(max(colour, 0.0), base.a);
    }
  `};var kl='"Rajdhani", "Orbitron", "Segoe UI", "Roboto", "Helvetica Neue", Arial, sans-serif',hi='"Share Tech Mono", "Roboto Mono", Consolas, "Courier New", monospace',fM="ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789#%&*+<>/\\",Yh=1024,Oi="rgb(255,0,0)",Pi="rgb(120,0,0)",as="rgb(70,0,0)",ui="rgb(0,255,0)",Zh=class{mesh;material;canvas;context;texture;lastKey="";placement;constructor(t,e){this.placement=t,this.canvas=document.createElement("canvas");let i=this.canvas.getContext("2d");if(!i)throw new Error("2D canvas unavailable for Jarvis labels");this.context=i,this.texture=new Mn(this.canvas),this.texture.colorSpace=xi,this.texture.minFilter=yi,this.texture.magFilter=Mt,this.texture.anisotropy=4,this.material=new ve({uniforms:{uMap:new W(this.texture),uColor:e.uColor,uHot:e.uHot,uTime:e.uTime,uOpacity:new W(1)},vertexShader:os,fragmentShader:ig,transparent:!0,depthWrite:!1,depthTest:!1,blending:zt,premultipliedAlpha:!0}),this.mesh=new qe(new Ct(1,1),this.material),this.mesh.renderOrder=6,this.applyPlacement(t)}get align(){return this.placement.align}applyPlacement(t){this.placement=t,this.mesh.position.set(t.x,t.y,.35),this.mesh.scale.set(t.width,t.height,1);let e=Math.round(Yh*t.height/t.width);(this.canvas.width!==Yh||this.canvas.height!==e)&&(this.canvas.width=Yh,this.canvas.height=e,this.texture.dispose(),this.lastKey="")}invalidate(){this.lastKey=""}update(t,e){if(t===this.lastKey)return;this.lastKey=t;let{width:i,height:n}=this.canvas;this.context.setTransform(1,0,0,1,0,0),this.context.fillStyle="#000",this.context.fillRect(0,0,i,n),e(this.context,i,n),this.texture.needsUpdate=!0}dispose(){this.texture.dispose(),this.material.dispose(),this.mesh.geometry.dispose()}},yg=class{target="";startedAt=0;set(t,e){t!==this.target&&(this.target=t,this.startedAt=e)}read(t){let e=t-this.startedAt,i=Math.floor(t*30),n="";for(let s=0;s<this.target.length;s++){let r=this.target[s],o=.1+s*.035;if(r===" "||e>=o)n+=r;else{let a=Math.abs(Math.sin((s+1)*12.9898+i*78.233))*43758.5453;n+=fM[Math.floor((a-Math.floor(a))*45)]}}return n}};function Gt(t,e,i,n,s){t.font=`${e} ${i}px ${n}`,t.letterSpacing=`${s}px`}function pM(t,e,i){return t==="left"?i:t==="right"?e-i:e/2}function xg(t,e,i,n,s){let r=pM(n,e,18);t.textAlign=n,t.textBaseline="alphabetic";let o=s.title.slice(0,Math.ceil(s.title.length*s.reveal));Gt(t,600,78,kl,16),t.fillStyle=Oi,t.fillText(o,r,i*.36);let a=i*.47,l=e*.82*s.reveal,c=n==="right"?r-l:n==="left"?r:r-l/2;t.fillStyle=Pi,t.fillRect(c,a,l,3),t.fillStyle=ui;let h=n==="right"?r-46:n==="left"?r:r-23;t.fillRect(h,a-4,46,11),Gt(t,600,40,kl,10),t.fillStyle=ui,t.fillText(s.state,r,i*.7),Gt(t,500,24,hi,6),t.fillStyle=Pi,t.fillText(s.subtitle,r,i*.9)}function jh(t){let e=Math.max(0,Math.floor(t));return[Math.floor(e/3600),Math.floor(e%3600/60),e%60].map(i=>String(i).padStart(2,"0")).join(":")}function _g(t){let e="";for(let i=0;i<t.bars.length;i++)e+=Math.round((t.bars[i]??0)*12).toString(16);return`${t.active?Math.round(t.db):"x"}|${t.active?Math.round(t.hz/2):"x"}|${Math.floor(t.uptimeSeconds)}|${e}`}function bg(t,e,i,n,s){let o=[["VOX",s.active?`${s.db.toFixed(1)} dB`:"--.- dB"],["PITCH",s.active&&s.hz>0?`${String(Math.round(s.hz)).padStart(4,"0")} Hz`:"---- Hz"],["UPTIME",jh(s.uptimeSeconds)]],a=Math.min(e-36,600),l=n==="left"?18:n==="right"?e-18-a:(e-a)/2,c=i*.2;o.forEach(([d,u],f)=>{let g=i*.2+f*c;t.textAlign="left",Gt(t,500,42,hi,6),t.fillStyle=Pi,t.fillText(d,l,g),t.textAlign="right",Gt(t,600,48,hi,4),t.fillStyle=f===0&&s.active?ui:Oi,t.fillText(u,l+a,g),t.fillStyle=as,t.fillRect(l,g+12,a,2)});let h=s.bars.length;if(h>0){let d=i*.7,u=i*.95,f=6,g=(a-f*(h-1))/h;for(let y=0;y<h;y++){let m=Math.max(.04,Math.min(1,s.bars[y]??0)),p=(u-d)*m;t.fillStyle=m>.7?ui:Oi,t.fillRect(l+y*(g+f),u-p,g,p)}}}var Kh=768,kt=38,mM=66;function Sg(t,e){return t==="wide"?[{id:"chrono",x:-2.24,y:1.2,z:-.22,width:1,height:.38,yaw:.42,pitch:.16,opacity:.8,bootDelay:1.5},{id:"log",x:-2.26,y:-.36,z:.34,width:1.06,height:.62,yaw:.42,pitch:0,opacity:1,bootDelay:1.35},{id:"tracking",x:-2.24,y:-1.3,z:-.22,width:1,height:.36,yaw:.42,pitch:-.16,opacity:.8,bootDelay:1.65},{id:"systems",x:2.24,y:1.27,z:-.22,width:1,height:.42,yaw:-.42,pitch:.16,opacity:.8,bootDelay:1.55},{id:"spectrum",x:2.26,y:.36,z:.34,width:1.06,height:.62,yaw:-.42,pitch:0,opacity:1,bootDelay:1.4},{id:"waveform",x:2.24,y:-1.24,z:-.22,width:1,height:.4,yaw:-.42,pitch:-.16,opacity:.8,bootDelay:1.7}]:e<3.05?[]:[{id:"spectrum",x:0,y:2.62,z:.2,width:1.5,height:.56,yaw:0,pitch:.2,opacity:.95,bootDelay:1.4},{id:"log",x:0,y:-2.68,z:.2,width:1.5,height:.56,yaw:0,pitch:-.2,opacity:.95,bootDelay:1.5}]}function $h(t,e,i,n){return t+(e-t)*(1-Math.exp(-i*n))}var Mg=class{id;mesh;material;hover=0;focus=0;flash=0;placement;canvas;context;texture;seed;lastKey="";constructor(t,e){this.id=t.id,this.placement=t,this.seed=(t.x*.37+t.y*.61+7)%1,this.canvas=document.createElement("canvas");let i=this.canvas.getContext("2d");if(!i)throw new Error("2D canvas unavailable for Jarvis panels");this.context=i,this.texture=new Mn(this.canvas),this.texture.colorSpace=xi,this.texture.minFilter=yi,this.texture.magFilter=Mt,this.texture.anisotropy=4,this.material=new ve({uniforms:{uMap:new W(this.texture),uColor:e.uColor,uHot:e.uHot,uTime:e.uTime,uOpacity:new W(0),uAspect:new W(t.width/t.height),uHover:new W(0),uFlash:new W(0),uReveal:new W(0),uSeed:new W(this.seed)},vertexShader:os,fragmentShader:cg,side:jt,transparent:!0,depthWrite:!1,depthTest:!1,blending:zt,premultipliedAlpha:!0}),this.mesh=new qe(new Ct(1,1),this.material),this.mesh.renderOrder=6,this.applyPlacement(t)}applyPlacement(t){this.placement=t,this.material.uniforms.uAspect.value=t.width/t.height;let e=Math.round(Kh*t.height/t.width);(this.canvas.width!==Kh||this.canvas.height!==e)&&(this.canvas.width=Kh,this.canvas.height=e,this.texture.dispose(),this.lastKey="")}invalidate(){this.lastKey=""}draw(t,e){if(t===this.lastKey)return;this.lastKey=t;let{width:i,height:n}=this.canvas;this.context.setTransform(1,0,0,1,0,0),this.context.fillStyle="#000",this.context.fillRect(0,0,i,n),e(this.context,i,n),this.texture.needsUpdate=!0}update(t,e){this.hover=$h(this.hover,e.hovered?1:0,10,t),this.focus=$h(this.focus,e.focused?1:0,7,t),this.flash*=Math.exp(-t*2.6);let i=this.placement,n=this.focus*.22,s=this.hover*.14+this.focus*.5,r=Math.sin(e.time*.6+this.seed*6.28)*.012;this.mesh.position.set(i.x*(1-n),i.y*(1-n)+r,i.z*e.depth+s);let o=1+this.hover*.05+this.focus*.25;this.mesh.scale.set(i.width*o,i.height*o,1);let a=1-this.focus*.75;this.mesh.rotation.set(i.pitch*a*Math.min(1,e.depth)+Math.sin(e.time*.4+this.seed*3)*.012,i.yaw*a*Math.min(1,e.depth),0);let l=Math.max(0,Math.min(1,(e.time-i.bootDelay)/.7)),c=this.material.uniforms;c.uReveal.value=1-Math.pow(1-l,3),c.uHover.value=Math.min(1,this.hover+this.focus*.7),c.uFlash.value=this.flash;let h=e.dimmed?.4:1,d=c.uOpacity.value;c.uOpacity.value=$h(d,i.opacity*h*e.gain*(l>0?1:0),8,t)}dispose(){this.texture.dispose(),this.material.dispose(),this.mesh.geometry.dispose()}};function Mr(t,e,i,n,s=!1){return t.textBaseline="alphabetic",t.textAlign="left",Gt(t,600,30,kl,6),t.fillStyle=Oi,t.fillText(i,kt,52),t.textAlign="right",Gt(t,500,22,hi,2),t.fillStyle=s?ui:Pi,t.fillText(n,e-kt,50),t.fillStyle=as,t.fillRect(kt,mM,e-76,2),t.fillStyle=ui,t.fillRect(kt,63,44,8),84}function wg(t){let e=t.active?`${Math.round(t.db)}|${Math.round(t.hz/4)}|`:"x|";for(let i=0;i<t.bars.length;i++)e+=Math.round((t.bars[i]??0)*24).toString(36),e+=Math.round((t.peaks[i]??0)*24).toString(36);return e}function Tg(t,e,i,n){let s=Mr(t,e,"VOICE SPECTRUM",n.active?`${n.db.toFixed(1)} dB`:"NO SIGNAL",n.active)+6,r=i-58,o=kt,a=e-kt,l=n.bars.length,c=5,h=(a-o-c*(l-1))/l;t.fillStyle=as;for(let d of[.25,.5,.75,1])t.fillRect(o,Math.round(r-(r-s)*d),a-o,1);for(let d=0;d<l;d++){let u=Math.max(.02,Math.min(1,n.bars[d]??0)),f=o+d*(h+c),g=(r-s)*u;t.fillStyle=u>.72?ui:Oi,t.fillRect(f,r-g,h,g);let y=Math.min(1,n.peaks[d]??0);y>u+.02&&(t.fillStyle=ui,t.fillRect(f,r-(r-s)*y-3,h,3))}t.fillStyle=Pi,t.fillRect(o,r+4,a-o,2),Gt(t,500,20,hi,2),t.textAlign="left",t.fillText("LF",o,i-24),t.textAlign="right",t.fillText("HF",a,i-24),t.textAlign="center",t.fillStyle=n.active&&n.hz>0?Oi:Pi,t.fillText(n.active&&n.hz>0?`PEAK ${Math.round(n.hz)} Hz`:"PEAK ---- Hz",e/2,i-24)}function Eg(t,e,i,n){let s=Mr(t,e,"WAVEFORM",n.active?"LIVE":"IDLE",n.active),r=i-30,o=(s+r)/2,a=(r-s)/2,l=kt,c=e-kt;t.fillStyle=as,t.fillRect(l,Math.round(o),c-l,1);for(let g=0;g<=8;g++){let y=Math.round(l+(c-l)*g/8);t.fillRect(y,o-(g%4===0?14:7),1,g%4===0?28:14)}let h=[],d=n.spectrum.length;for(let g=0;g<6;g++){let y=Math.floor(g/6*d),m=Math.floor((g+1)/6*d),p=0;for(let x=y;x<m;x++)p=Math.max(p,n.spectrum[x]??0);h.push([p,1.5+g*2.1])}let u=n.active?.3+n.level*.7:.015;t.beginPath();let f=160;for(let g=0;g<=f;g++){let y=g/f,m=0;for(let _=0;_<h.length;_++){let[T,w]=h[_];m+=T*Math.sin(y*w*Math.PI*2+n.time*(3+_*1.7)+_)}let p=.5-.5*Math.cos(y*Math.PI*2),x=o-Math.max(-1,Math.min(1,m/2.4*u*p))*a,E=l+(c-l)*y;g===0?t.moveTo(E,x):t.lineTo(E,x)}t.lineWidth=3,t.lineJoin="round",t.strokeStyle=n.active&&n.level>.45?ui:Oi,t.stroke()}function Ag(t,e,i,n){let s=Mr(t,e,"SYSTEMS",`${n.filter(c=>c.hot).length}/${n.length} ACTIVE`),r=i-s-18,o=Math.max(1,Math.floor(r/46)),a=n.slice(0,o),l=r/Math.max(a.length,1);a.forEach((c,h)=>{let d=s+l*(h+.5)+10;t.fillStyle=c.hot?ui:Pi,t.fillRect(kt,d-20,12,12),t.textAlign="left",Gt(t,500,26,hi,3),t.fillStyle=Pi,t.fillText(c.label,66,d-8),t.textAlign="right",Gt(t,600,28,hi,2),t.fillStyle=c.hot?ui:Oi,t.fillText(c.value,e-kt,d-8)})}function Jh(t,e){return t?Math.min(t.text.length,Math.floor((e-t.bornAt)*70)):0}function Rg(t,e,i,n,s){let r=Mr(t,e,"EVENT LOG",`${String(n.length?n[n.length-1].id:0).padStart(4,"0")}`),o=42,a=Math.max(1,Math.floor((i-r-14)/o)),l=n.slice(-a),c=l[l.length-1];l.forEach((h,d)=>{let u=r+o*(d+1)-12,f=h===c;t.textAlign="left",Gt(t,500,22,hi,1),t.fillStyle=as,t.fillText(h.stamp,kt,u),Gt(t,f?600:500,25,hi,1),t.fillStyle=f?ui:d>=l.length-3?Oi:Pi;let g=h.text;if(f){let y=Jh(h,s);g=h.text.slice(0,y)+(y<h.text.length?"\u2588":"")}t.fillText(gM(t,g,e-76-132),170,u)}),l.length===0&&(Gt(t,500,24,hi,2),t.fillStyle=Pi,t.textAlign="left",t.fillText("AWAITING EVENTS",kt,r+34))}function gM(t,e,i){if(t.measureText(e).width<=i)return e;let n=e;for(;n.length>1&&t.measureText(`${n}\u2026`).width>i;)n=n.slice(0,-1);return`${n}\u2026`}function Cg(t){let e=(i,n)=>Math.round(i/n);return`${t.active?`${e(t.x,.02)}|${e(t.y,.02)}`:"x"}|${e(t.yaw,.01)}|${e(t.pitch,.01)}|${e(t.zoom,.01)}`}function Fl(t,e){return`${t<0?"-":"+"}${Math.abs(t).toFixed(e)}`}function Pg(t,e,i,n){let s=Mr(t,e,"TRACKING",n.active?"TARGET LOCK":"NO TARGET",n.active),r=i-s-22,o=kt+r/2,a=s+r/2;if(t.strokeStyle=Pi,t.lineWidth=2,t.strokeRect(kt,s,r,r),t.fillStyle=as,t.fillRect(kt,Math.round(a),r,1),t.fillRect(Math.round(o),s,1,r),t.beginPath(),t.arc(o,a,r*.3,0,Math.PI*2),t.strokeStyle=as,t.stroke(),n.active){let u=o+Math.max(-3,Math.min(3,n.x))/3*(r/2-6),f=a-Math.max(-3,Math.min(3,n.y))/3*(r/2-6);t.fillStyle=ui,t.fillRect(u-5,f-5,10,10),t.fillStyle=Oi,t.fillRect(u-16,Math.round(f),32,1),t.fillRect(Math.round(u),f-16,1,32)}let l=kt+r+34,c=[["POS",n.active?`${Fl(n.x,2)} ${Fl(n.y,2)}`:"--.-- --.--"],["ATT",`${Fl(n.yaw*180/Math.PI,0)}\xB0 ${Fl(n.pitch*180/Math.PI,0)}\xB0`],["ZOOM",`${n.zoom.toFixed(2)}x`]],h=r/c.length;c.forEach(([d,u],f)=>{let g=s+h*(f+.5)+9;t.textAlign="left",Gt(t,500,24,hi,3),t.fillStyle=Pi,t.fillText(d,l,g),t.textAlign="right",Gt(t,600,27,hi,1),t.fillStyle=f===0&&n.active?ui:Oi,t.fillText(u,e-kt,g)})}var vM=["SUN","MON","TUE","WED","THU","FRI","SAT"],yM=["JAN","FEB","MAR","APR","MAY","JUN","JUL","AUG","SEP","OCT","NOV","DEC"];function Qh(t){return[t.getHours(),t.getMinutes(),t.getSeconds()].map(e=>String(e).padStart(2,"0")).join(":")}function Ig(t,e,i,n,s){let r=Mr(t,e,"CHRONO",`${vM[n.getDay()]} ${String(n.getDate()).padStart(2,"0")} ${yM[n.getMonth()]} ${n.getFullYear()}`),o=r+(i-r)*.62;t.textAlign="left",Gt(t,600,92,hi,4),t.fillStyle=ui,t.fillText(Qh(n),kt,o),t.textAlign="right",Gt(t,500,22,hi,3),t.fillStyle=Pi,t.fillText("SESSION",e-kt,o-42),Gt(t,600,30,hi,2),t.fillStyle=Oi,t.fillText(jh(s),e-kt,o)}var Eo={name:"OutputShader",uniforms:{tDiffuse:{value:null},toneMappingExposure:{value:1}},vertexShader:`
		precision highp float;

		uniform mat4 modelViewMatrix;
		uniform mat4 projectionMatrix;

		attribute vec3 position;
		attribute vec2 uv;

		varying vec2 vUv;

		void main() {

			vUv = uv;
			gl_Position = projectionMatrix * modelViewMatrix * vec4( position, 1.0 );

		}`,fragmentShader:`

		precision highp float;

		uniform sampler2D tDiffuse;

		#include <tonemapping_pars_fragment>
		#include <colorspace_pars_fragment>

		varying vec2 vUv;

		void main() {

			gl_FragColor = texture2D( tDiffuse, vUv );

			// tone mapping

			#ifdef LINEAR_TONE_MAPPING

				gl_FragColor.rgb = LinearToneMapping( gl_FragColor.rgb );

			#elif defined( REINHARD_TONE_MAPPING )

				gl_FragColor.rgb = ReinhardToneMapping( gl_FragColor.rgb );

			#elif defined( CINEON_TONE_MAPPING )

				gl_FragColor.rgb = CineonToneMapping( gl_FragColor.rgb );

			#elif defined( ACES_FILMIC_TONE_MAPPING )

				gl_FragColor.rgb = ACESFilmicToneMapping( gl_FragColor.rgb );

			#elif defined( AGX_TONE_MAPPING )

				gl_FragColor.rgb = AgXToneMapping( gl_FragColor.rgb );

			#elif defined( NEUTRAL_TONE_MAPPING )

				gl_FragColor.rgb = NeutralToneMapping( gl_FragColor.rgb );

			#elif defined( CUSTOM_TONE_MAPPING )

				gl_FragColor.rgb = CustomToneMapping( gl_FragColor.rgb );

			#endif

			// color space

			#ifdef SRGB_TRANSFER

				gl_FragColor = sRGBTransferOETF( gl_FragColor );

			#endif

		}`};var zl=class extends zi{constructor(){super(),this.isOutputPass=!0,this.uniforms=Rn.clone(Eo.uniforms),this.material=new sr({name:Eo.name,uniforms:this.uniforms,vertexShader:Eo.vertexShader,fragmentShader:Eo.fragmentShader}),this._fsQuad=new is(this.material),this._outputColorSpace=null,this._toneMapping=null}render(e,i,n){this.uniforms.tDiffuse.value=n.texture,this.uniforms.toneMappingExposure.value=e.toneMappingExposure,(this._outputColorSpace!==e.outputColorSpace||this._toneMapping!==e.toneMapping)&&(this._outputColorSpace=e.outputColorSpace,this._toneMapping=e.toneMapping,this.material.defines={},Ze.getTransfer(this._outputColorSpace)===ot&&(this.material.defines.SRGB_TRANSFER=""),this._toneMapping===no?this.material.defines.LINEAR_TONE_MAPPING="":this._toneMapping===so?this.material.defines.REINHARD_TONE_MAPPING="":this._toneMapping===ro?this.material.defines.CINEON_TONE_MAPPING="":this._toneMapping===En?this.material.defines.ACES_FILMIC_TONE_MAPPING="":this._toneMapping===ao?this.material.defines.AGX_TONE_MAPPING="":this._toneMapping===lo?this.material.defines.NEUTRAL_TONE_MAPPING="":this._toneMapping===oo&&(this.material.defines.CUSTOM_TONE_MAPPING=""),this.material.needsUpdate=!0),this.renderToScreen===!0?(e.setRenderTarget(null),this._fsQuad.render(e)):(e.setRenderTarget(i),this.clear&&e.clear(e.autoClearColor,e.autoClearDepth,e.autoClearStencil),this._fsQuad.render(e))}dispose(){this.material.dispose(),this._fsQuad.dispose()}};var xM=35,wr=8,cn=64,eu=20,Dg=4,Cs=-.38,_M=.35,Ol=32,bM=-1.82,Lg=-2.2,SM=8,Ug=5.6,MM=2.4,wM=24,Ng={idle:{spin:1,glow:.55,sweep:0,chase:0,flow:.35,focus:1,core:.25,meter:.1,dust:.6},listening:{spin:.55,glow:.8,sweep:1,chase:0,flow:-1,focus:.962,core:.45,meter:.18,dust:.45},thinking:{spin:3.2,glow:.92,sweep:0,chase:1,flow:.6,focus:1,core:1,meter:0,dust:1.6},speaking:{spin:1.35,glow:.75,sweep:0,chase:0,flow:1,focus:1.015,core:.35,meter:0,dust:1.1}},kg={idle:"STANDBY",listening:"LISTENING",thinking:"PROCESSING",speaking:"RESPONDING"},Fg={info:{wave:.22,sparks:6,glitch:.08,flash:.15,burst:.5,alert:0,label:"NOTICE"},message:{wave:.3,sparks:10,glitch:.1,flash:.25,burst:.8,alert:0,label:"MESSAGE RECEIVED"},tool:{wave:.36,sparks:14,glitch:.18,flash:.2,burst:1,alert:0,label:"TOOL CALL"},success:{wave:.6,sparks:26,glitch:.1,flash:.8,burst:.7,alert:0,label:"TASK COMPLETE"},warning:{wave:.45,sparks:12,glitch:.45,flash:.3,burst:.5,alert:.55,label:"WARNING"},error:{wave:.7,sparks:20,glitch:.9,flash:.4,burst:.4,alert:1,label:"ERROR"}},zg={idle:"[ STANDBY ]",listening:"[ LISTENING ]",thinking:"[ PROCESSING ]",speaking:"[ RESPONDING ]"};function Kt(t,e,i,n){return t+(e-t)*(1-Math.exp(-i*n))}function Ii(t){return t<0?0:t>1?1:t}function tu(t){let e=1-Ii(t);return 1-e*e*e}var Og=class{scene;camera;renderer;audio;config;onDoubleClick=null;root=new Yt;tilt=new Yt;hud=new Yt;colors;uTime=new W(0);uRunnerPhase=new W(0);uWavePhase=new W(0);uWaveAmp=new W(.12);uStreamPhase=new W(0);streamDirection=1;rings=[];reactorMesh;reactorUniforms;reactorAngle=0;spectrumData=new Uint8Array(cn);spectrumTexture;fxMesh;fxUniforms;coreMesh;coreUniforms;globe;globeUniforms;crosshairs=[];markers=[];tracker;traceMesh=null;traceUniforms;padMesh=null;padUniforms;circuitTraces=zm();backdropMesh;backdropUniforms;dust=null;dustUniforms;bokeh=null;bokehUniforms;sparks=null;sparkUniforms;gridMesh;gridUniforms;latticeGroup=new Yt;lattice=[];reticle;reticleUniforms;panels=[];hoveredPanel=null;focusedPanel=null;panelBars=new Float32Array(Ol);panelPeaks=new Float32Array(Ol);panelClock=0;logLines=[];logCounter=0;statuses=new Map;fps=60;fpsShown=60;fpsShownAt=-1;titleLabel;telemetryLabel;stateText=new yg;telemetryClock=0;telemetryBars=new Float32Array(eu);composer;renderPass;bloomPass;hologramPass;outputPass;drawingBufferSize=new oe;scratch=new oe;previousToneMapping;previousToneMappingExposure;previousPixelRatio;previousCamera;state="idle";mood={...Ng.idle};elapsed=0;lastFrameTime=0;animationFrameId=null;disposed=!1;flowPhase=0;sweepAngle=Math.PI/2;glitch=0;aberrationKick=0;flash=0;waves=Array.from({length:Dg},()=>({radius:0,strength:0,width:.02,speed:0}));analyzer=new Wh({bandCount:cn});syntheticAnalyzer=new Wh({bandCount:cn});syntheticSpectrum=new Uint8Array(1024);silentSpeech=0;drive=0;lastFrame=null;externalLevel=0;externalLevelAt=-1;layout="wide";fitScale=1;lastAspect=0;pointer=new oe;pointerSeenAt=-10;hover=0;hoverTarget=0;tiltCurrent=new oe;dragOffset=new oe;dragVelocity=new oe;drag={active:!1,lastX:0,lastY:0,lastT:0,moved:0,downAt:0};pointerLocal=new oe(99,99);pointerInfluence=0;raycaster=new Ms;hudPlane=new gi;scratch3=new P;scratchMatrix=new at;removeListeners=[];pointerInside=!1;pointerPrevious=new oe(99,99);pointerSpeed=0;press=0;ping=0;over=0;zoom=0;zoomTarget=0;zoomAt=-100;depthScale=1;attention=1;windowActive=!0;online=!0;typing=0;burst=0;alertMix=0;gyro=new oe;gyroBase=null;gyroAt=-100;constructor(t,e,i,n={}){this.scene=t,this.camera=e,this.renderer=i,this.audio=n.audio;let s=d=>Object.fromEntries(Object.entries(d??{}).filter(([,u])=>u!==void 0)),{audio:r,color:o,...a}=n,l={...Vh(),...s(a)};this.config={...l,color:{...wo(l.palettePreset),...s(o)}},this.colors={primary:new W(new L),secondary:new W(new L),accent:new W(new L),alert:new W(new L),background:new W(new L),backgroundGlow:new W(new L)},this.applyColors(),this.spectrumTexture=new nr(this.spectrumData,cn,1,co,li),this.spectrumTexture.minFilter=Mt,this.spectrumTexture.magFilter=Mt,this.spectrumTexture.wrapS=Ti,this.spectrumTexture.needsUpdate=!0,this.previousCamera={fov:e.fov,position:e.position.clone(),quaternion:e.quaternion.clone()},this.camera.fov=xM,this.camera.updateProjectionMatrix(),this.resetCamera(),this.previousToneMapping=i.toneMapping,this.previousToneMappingExposure=i.toneMappingExposure,this.renderer.toneMapping=En,this.renderer.toneMappingExposure=1.05,this.root.name="jarvis",this.root.add(this.tilt),this.tilt.add(this.hud),this.scene.add(this.root),this.createBackdrop(),this.createFx(),this.createRings(),this.createReactor(),this.createCore(),this.createGlobe(),this.createLattice(),this.createGrid(),this.createCrosshairs(),this.createMarkers(),this.createLabels(),this.createReticle(),this.createParticles(),this.computeFit(!0),this.previousPixelRatio=i.getPixelRatio(),i.setPixelRatio(this.renderScale());let c=i.getSize(new oe),h=new Rt(1,1,{type:Ot,samples:this.msaaSamples()});this.composer=new _r(i,h),this.composer.setPixelRatio(i.getPixelRatio()),this.composer.setSize(c.x,c.y),this.renderPass=new br(t,e),this.bloomPass=new ss(new oe(c.x,c.y),1.1,.55,.06),this.hologramPass=new ns(vg),this.outputPass=new zl,this.composer.addPass(this.renderPass),this.composer.addPass(this.bloomPass),this.composer.addPass(this.hologramPass),this.composer.addPass(this.outputPass),i.getDrawingBufferSize(this.drawingBufferSize),this.hologramPass.uniforms.uResolution.value.copy(this.drawingBufferSize),this.stateText.set(zg.idle,0),this.log("HOLOGRAPHIC INTERFACE ONLINE"),this.setupPointer(),this.setupEnvironment(),this.setupFontReload(),this.startAnimation()}additive(t){return new ve({side:jt,transparent:!0,depthWrite:!1,depthTest:!1,blending:zt,premultipliedAlpha:!0,...t})}createBackdrop(){this.backdropUniforms={uBase:this.colors.background,uGlow:this.colors.backgroundGlow,uSecondary:this.colors.secondary,uResolution:new W(new oe(1,1)),uCenter:new W(new oe(.5,.5)),uTime:this.uTime,uLevel:new W(0)};let t=new ve({uniforms:this.backdropUniforms,vertexShader:mg,fragmentShader:gg,depthWrite:!1,depthTest:!1});this.backdropMesh=new qe(new Ct(1,1),t),this.backdropMesh.frustumCulled=!1,this.backdropMesh.renderOrder=-100,this.backdropMesh.visible=this.config.backdrop,this.root.add(this.backdropMesh)}createFx(){this.fxUniforms={uPrimary:this.colors.primary,uSecondary:this.colors.secondary,uHot:this.colors.accent,uTime:this.uTime,uCore:new W(1),uSweep:new W(0),uSweepAngle:new W(0),uHover:new W(0),uLevel:new W(0),uWaveAmp:this.uWaveAmp,uWavePhase:this.uWavePhase,uWaves:new W(Array.from({length:Dg},()=>new yt))},this.fxMesh=new qe(new Ct(7.6,7.6),this.additive({uniforms:this.fxUniforms,vertexShader:Km,fragmentShader:$m})),this.fxMesh.position.z=-.01,this.fxMesh.renderOrder=1,this.hud.add(this.fxMesh)}createRings(){for(let t of km()){let e=Math.abs(t.tickLength)*Math.max(1,t.majorScale),i=Math.max(t.width*3,t.nodeSize*.6)+e+.02,n=Math.max(0,t.radius-i),s=t.radius+i,r=Math.min(512,Math.max(64,Math.round(t.radius*180))),o=t.radius*7.31,a={uColor:this.colors[t.role],uHot:this.colors.accent,uOpacity:new W(t.opacity),uRadius:new W(t.radius),uWidth:new W(t.width),uArcStart:new W(t.arcStart),uArcLength:new W(t.arcLength),uReveal:new W(0),uDashCount:new W(t.dashCount),uDashDuty:new W(t.dashDuty),uTickCount:new W(t.tickCount),uTickLength:new W(t.tickLength),uTickWidth:new W(t.tickWidth),uMajorEvery:new W(t.majorEvery),uMajorScale:new W(t.majorScale),uNodeCount:new W(t.nodeCount),uNodeSize:new W(t.nodeSize),uNodeDensity:new W(t.nodeDensity),uMeter:new W(t.meter?1:0),uMeterValue:new W(0),uChase:new W(0),uTime:this.uTime,uGain:new W(1),uSeed:new W(o),uRunners:new W(t.runners),uRunnerSpeed:new W(t.runnerSpeed),uFlowPhase:this.uRunnerPhase,uWaveAmp:this.uWaveAmp,uWavePhase:this.uWavePhase},l=new qe(new nn(n,s,r,1),this.additive({uniforms:a,vertexShader:qh,fragmentShader:Gm}));l.position.z=t.z,l.renderOrder=3,this.hud.add(l);let c=null;if(t.wall>0){c={uColor:this.colors[t.role],uHot:this.colors.accent,uOpacity:new W(t.opacity*.85),uHeight:new W(t.wall),uArcStart:a.uArcStart,uArcLength:a.uArcLength,uReveal:a.uReveal,uDashCount:new W(t.meter?0:t.dashCount),uDashDuty:a.uDashDuty,uRunners:a.uRunners,uRunnerSpeed:a.uRunnerSpeed,uFlowPhase:this.uRunnerPhase,uSeed:a.uSeed,uGain:a.uGain,uWaveAmp:this.uWaveAmp,uWavePhase:this.uWavePhase,uRadius:a.uRadius};let h=new Xr(t.radius,t.radius,t.wall,r,1,!0);h.rotateX(Math.PI/2);let d=new qe(h,this.additive({uniforms:c,vertexShader:Wm,fragmentShader:Xm}));d.position.z=-t.wall/2,d.renderOrder=3,l.add(d)}this.rings.push({spec:t,mesh:l,uniforms:a,wallUniforms:c,angle:0})}}createReactor(){let t=Fm(),e=new Zn(1,1,1,3,1,1),i=new ar;i.index=e.index,i.setAttribute("position",e.getAttribute("position")),i.setAttribute("normal",e.getAttribute("normal")),i.setAttribute("uv",e.getAttribute("uv"));let n=new Float32Array(t.length*4),s=new Float32Array(t.length*4),r=new Float32Array(t.length);t.forEach((a,l)=>{n.set([a.angle,a.radius,a.arc,a.thickness],l*4),s.set([a.row,a.seed,a.z,a.kind],l*4),r[l]=a.depth}),i.setAttribute("aBlock",new Xn(n,4)),i.setAttribute("aMeta",new Xn(s,4)),i.setAttribute("aDepth",new Xn(r,1)),i.instanceCount=t.length,this.reactorUniforms={uSpectrum:new W(this.spectrumTexture),uTime:this.uTime,uRotation:new W(0),uReactivity:new W(this.config.reactivity),uLevel:new W(0),uFocus:new W(1),uBoot:new W(0),uRowCount:new W(5),uPointerAngle:new W(0),uPointerNear:new W(0),uWaveAmp:this.uWaveAmp,uWavePhase:this.uWavePhase,uPrimary:this.colors.primary,uHot:this.colors.accent,uAlert:this.colors.alert,uGain:new W(1)};let o=this.additive({uniforms:this.reactorUniforms,vertexShader:qm,fragmentShader:Ym});o.side=sn,this.reactorMesh=new qe(i,o),this.reactorMesh.frustumCulled=!1,this.reactorMesh.renderOrder=4,this.hud.add(this.reactorMesh)}createGlobe(){let t=[],e=[];for(let r=1;r<9;r++){let o=r/9*Math.PI,a=Math.sin(o),l=Math.round(150*a)+12;for(let c=0;c<l;c++){let h=c/l*Math.PI*2;t.push(Math.cos(h)*a,Math.cos(o),Math.sin(h)*a),e.push(Math.random())}}let n=12;for(let r=0;r<n;r++){let o=r/n*Math.PI*2;for(let a=1;a<90;a++){let l=a/90*Math.PI;t.push(Math.cos(o)*Math.sin(l),Math.cos(l),Math.sin(o)*Math.sin(l)),e.push(Math.random())}}let s=new ft;s.setAttribute("position",new Ke(t,3)),s.setAttribute("aSeed",new Ke(e,1)),this.globeUniforms={uColor:this.colors.primary,uTime:this.uTime,uRadius:new W(.58),uSize:new W(2.6),uPixelRatio:new W(this.renderer.getPixelRatio()),uDistance:new W(wr),uLevel:new W(0),uReveal:new W(0),uOpacity:new W(.32)},this.globe=new Ei(s,this.additive({uniforms:this.globeUniforms,vertexShader:Zm,fragmentShader:jm})),this.globe.rotation.x=.38,this.globe.renderOrder=2,this.hud.add(this.globe)}createLattice(){let t=[{solid:new Zr(.33,1),opacity:.34,axis:new P(.3,1,.2),speed:.045},{solid:new jr(.2,0),opacity:.6,axis:new P(-1,.4,.6),speed:-.08}];for(let{solid:e,opacity:i,axis:n,speed:s}of t){let r=new Yr(e,1);e.dispose();let o={uColor:this.colors.primary,uHot:this.colors.accent,uOpacity:new W(0),uHeat:new W(0),uSwell:new W(0)},a=new Hr(r,this.additive({uniforms:o,vertexShader:dg,fragmentShader:fg}));a.renderOrder=4,this.latticeGroup.add(a),this.lattice.push({lines:a,uniforms:o,axis:n.normalize(),speed:s,opacity:i})}this.latticeGroup.rotation.set(.35,.2,0),this.hud.add(this.latticeGroup)}createGrid(){this.gridUniforms={uColor:this.colors.secondary,uHot:this.colors.primary,uOpacity:new W(0),uLevel:new W(0),uWavePhase:this.uWavePhase,uExtent:new W(new oe(SM,Ug)),uCentre:new W(new oe(0,Lg)),uPointerX:new W(0),uPointerAmt:new W(0),uWaves:this.fxUniforms.uWaves},this.gridMesh=new qe(new Ct(16,Ug*2),this.additive({uniforms:this.gridUniforms,vertexShader:hg,fragmentShader:ug})),this.gridMesh.rotation.x=-Math.PI/2,this.gridMesh.position.set(0,bM,Lg),this.gridMesh.frustumCulled=!1,this.gridMesh.renderOrder=0,this.gridMesh.visible=this.config.grid,this.hud.add(this.gridMesh)}createReticle(){this.reticleUniforms={uColor:this.colors.primary,uHot:this.colors.accent,uOpacity:new W(0),uTime:this.uTime,uPress:new W(0),uPing:new W(0),uOver:new W(0)},this.reticle=new qe(new Ct(1,1),this.additive({uniforms:this.reticleUniforms,vertexShader:os,fragmentShader:pg})),this.reticle.scale.setScalar(.36),this.reticle.position.set(99,99,0),this.reticle.renderOrder=8,this.hud.add(this.reticle)}syncPanels(t){let e=new Set(t.map(n=>n.id));this.panels=this.panels.filter(n=>e.has(n.id)?!0:(this.hud.remove(n.mesh),n.dispose(),!1));let i={uColor:this.colors.primary,uHot:this.colors.accent,uTime:this.uTime};for(let n of t){let s=this.panels.find(o=>o.id===n.id);if(s){s.applyPlacement(n);continue}let r=new Mg(n,i);r.mesh.visible=this.config.panels,this.hud.add(r.mesh),this.panels.push(r)}this.hoveredPanel&&!e.has(this.hoveredPanel.id)&&(this.hoveredPanel=null),this.focusedPanel&&!e.has(this.focusedPanel)&&(this.focusedPanel=null)}createCore(){this.coreUniforms={uPrimary:this.colors.primary,uHot:this.colors.accent,uCore:new W(1)},this.coreMesh=new qe(new Ui(.04,32,16),this.additive({uniforms:this.coreUniforms,vertexShader:Jm,fragmentShader:Qm})),this.coreMesh.renderOrder=5,this.hud.add(this.coreMesh)}createCrosshairs(){for(let i of[0,Math.PI/2]){let n={uColor:this.colors.primary,uOpacity:new W(.9),uHalfLength:new W(4.2),uPlaneHeight:new W(.03),uLineHalf:new W(.0022),uReveal:new W(0),uTime:this.uTime},s=new qe(new Ct(4.2*2,.03),this.additive({uniforms:n,vertexShader:os,fragmentShader:tg}));s.rotation.z=i,s.position.z=.01,s.renderOrder=2,this.hud.add(s),this.crosshairs.push({mesh:s,uniforms:n})}}createMarker(t){let e={uColor:this.colors[t.role],uHot:this.colors.accent,uShape:new W(t.shape==="bracket"?0:t.shape==="square"?1:2),uOpacity:new W(0),uTime:this.uTime,uLevel:new W(0)},i=new qe(new Ct(1,1),this.additive({uniforms:e,vertexShader:os,fragmentShader:eg}));return i.position.set(t.x,t.y,t.z),i.scale.set(t.width,t.height,1),i.rotation.z=t.rotation,i.renderOrder=5,this.hud.add(i),{spec:t,mesh:i,uniforms:e}}createMarkers(){this.markers=Bm().map(t=>this.createMarker(t)),this.tracker=this.createMarker({shape:"caret",x:0,y:1.43,z:.12,width:.045,height:.036,rotation:Math.PI,role:"accent",opacity:0})}buildTraces(t){this.traceMesh&&(this.hud.remove(this.traceMesh),this.traceMesh.geometry.dispose()),this.padMesh&&(this.hud.remove(this.padMesh),this.padMesh.geometry.dispose());let e=[],i=[],n=[],s=[],r=[],o=[];for(let u of t){let f=0;for(let p=1;p<u.points.length;p++){let[x,E]=u.points[p-1],[_,T]=u.points[p];f+=Math.hypot(_-x,T-E)}let g=u.width*.5,y=Math.max(g*3,.012),m=0;for(let p=1;p<u.points.length;p++){let[x,E]=u.points[p-1],[_,T]=u.points[p],w=Math.hypot(_-x,T-E);if(w<1e-5)continue;let v=-(T-E)/w*y,S=(_-x)/w*y,I=e.length/3;e.push(x+v,E+S,Cs,x-v,E-S,Cs,_+v,T+S,Cs,_-v,T-S,Cs),i.push(m,m,m+w,m+w),n.push(y,-y,y,-y);for(let C=0;C<4;C++)s.push(f,u.seed,u.boost,g);r.push(I,I+1,I+2,I+2,I+1,I+3),m+=w}if(u.pad){let[p,x]=u.points[u.points.length-1];o.push(p,x,.026,u.seed)}}let a=new ft;a.setAttribute("position",new Ke(e,3)),a.setAttribute("aDist",new Ke(i,1)),a.setAttribute("aSide",new Ke(n,1)),a.setAttribute("aTrace",new Ke(s,4)),a.setIndex(r),this.traceUniforms||(this.traceUniforms={uColor:this.colors.secondary,uPulseColor:this.colors.primary,uTime:this.uTime,uFlow:new W(1),uFlowPhase:new W(0),uPulse:new W(.4),uOpacity:new W(1),uReveal:new W(0),uWaveAmp:this.uWaveAmp,uWavePhase:this.uWavePhase});let l=this.traceMesh?.material??this.additive({uniforms:this.traceUniforms,vertexShader:`
  attribute float aDist;
  attribute float aSide;
  attribute vec4 aTrace; // length, seed, boost, line half-width
  varying float vDist;
  varying float vSide;
  varying vec4 vTrace;
  varying float vRadius;
  void main() {
    vDist = aDist;
    vSide = aSide;
    vTrace = aTrace;
    vRadius = length(position.xy);
    gl_Position = projectionMatrix * modelViewMatrix * vec4(position, 1.0);
  }
`,fragmentShader:`
  precision highp float;
  
  #define TAU 6.28318530718
  #define PI 3.14159265359

  float hash11(float p) {
    p = fract(p * 0.1031);
    p *= p + 33.33;
    p *= p + p;
    return fract(p);
  }

  float hash21(vec2 p) {
    vec3 p3 = fract(vec3(p.xyx) * 0.1031);
    p3 += dot(p3, p3.yzx + 33.33);
    return fract((p3.x + p3.y) * p3.z);
  }

  // Coverage of a band of the given half-width at distance d, given the pixel size.
  float aaBand(float d, float halfWidth, float px) {
    float w = max(halfWidth, px * 0.5);
    float coverage = 1.0 - smoothstep(w - px * 0.5, w + px * 0.5, d);
    return coverage * clamp(halfWidth / w, 0.0, 1.0);
  }

  // A light comet travelling around a circle: sharp head, exponential tail behind it.
  // along: 0..1 around the circle; count: comets per turn; phase: integrated flow; speed:
  // signed turns per unit of phase.
  float comet(float along, float count, float phase, float speed, float seed) {
    if (count < 0.5) return 0.0;
    float dir = speed < 0.0 ? -1.0 : 1.0;
    float f = fract(dir * along * count - phase * abs(speed) + seed);
    return pow(f, 26.0);
  }


  uniform vec3 uColor;
  uniform vec3 uPulseColor;
  uniform float uTime;
  uniform float uFlow;      // +1 outward (speaking), -1 inward (listening)
  uniform float uFlowPhase; // integrated on the CPU so speed changes never jump the pulses
  uniform float uPulse;
  uniform float uOpacity;
  uniform float uReveal;
  uniform float uWaveAmp;
  uniform float uWavePhase;

  varying float vDist;
  varying float vSide;
  varying vec4 vTrace;
  varying float vRadius;

  void main() {
    float len = vTrace.x;
    float seed = vTrace.y;
    float boost = vTrace.z;

    // vSide is the world-space offset from the centre line; the ribbon is wider than the line
    // so a one-pixel trace never loses fragments to rasterisation.
    float across = aaBand(abs(vSide), vTrace.w, fwidth(vSide));
    float glow = aaBand(abs(vSide), vTrace.w * 3.0, fwidth(vSide)) * 0.25;

    // Drawn in from the ring outward during boot.
    float reveal = 1.0 - smoothstep(uReveal * (len + 0.2) - 0.2, uReveal * (len + 0.2), vDist);

    float base = 0.24 * smoothstep(0.0, 0.06, vDist);

    // Pulses: a sharp head with an exponential tail behind it.
    float s = uFlow >= 0.0 ? vDist : len - vDist;
    float phase = uFlowPhase * (0.45 + seed * 0.55);
    float period = len + 0.8;
    float head = mod(phase + seed * period, period) - 0.4;
    float d = head - s;
    float pulse = d > 0.0 ? exp(-d * 9.0) : exp(d * 70.0);
    // Second, offset pulse on longer traces.
    float head2 = mod(phase + (seed + 0.5) * period, period) - 0.4;
    float d2 = head2 - s;
    pulse = max(pulse, (d2 > 0.0 ? exp(-d2 * 9.0) : exp(d2 * 70.0)) * step(1.0, len));

    float wave = 1.0 + uWaveAmp * sin(vRadius * 7.0 - uWavePhase);
    float energy = (base * uOpacity * wave * across + pulse * uPulse * (across + glow)) * boost * reveal;
    vec3 colour = mix(uColor, uPulseColor, clamp(pulse * uPulse, 0.0, 1.0));
    gl_FragColor = vec4(colour * energy, clamp(energy, 0.0, 1.0));
  }
`});this.traceMesh=new qe(a,l),this.traceMesh.frustumCulled=!1,this.traceMesh.renderOrder=2,this.hud.add(this.traceMesh);let c=new Ct(1,1),h=new ar;h.index=c.index,h.setAttribute("position",c.getAttribute("position")),h.setAttribute("aPad",new Xn(new Float32Array(o),4)),h.instanceCount=o.length/4,this.padUniforms||(this.padUniforms={uColor:this.colors.primary,uTime:this.uTime,uOpacity:new W(.85),uReveal:new W(0)});let d=this.padMesh?.material??this.additive({uniforms:this.padUniforms,vertexShader:`
  attribute vec4 aPad; // x, y, size, seed
  uniform float uTime;
  varying vec2 vUv;
  varying float vSeed;
  void main() {
    vUv = position.xy + 0.5;
    vSeed = aPad.w;
    vec3 p = vec3(aPad.xy + position.xy * aPad.z, 0.0);
    gl_Position = projectionMatrix * modelViewMatrix * vec4(p, 1.0);
  }
`,fragmentShader:`
  precision highp float;
  
  #define TAU 6.28318530718
  #define PI 3.14159265359

  float hash11(float p) {
    p = fract(p * 0.1031);
    p *= p + 33.33;
    p *= p + p;
    return fract(p);
  }

  float hash21(vec2 p) {
    vec3 p3 = fract(vec3(p.xyx) * 0.1031);
    p3 += dot(p3, p3.yzx + 33.33);
    return fract((p3.x + p3.y) * p3.z);
  }

  // Coverage of a band of the given half-width at distance d, given the pixel size.
  float aaBand(float d, float halfWidth, float px) {
    float w = max(halfWidth, px * 0.5);
    float coverage = 1.0 - smoothstep(w - px * 0.5, w + px * 0.5, d);
    return coverage * clamp(halfWidth / w, 0.0, 1.0);
  }

  // A light comet travelling around a circle: sharp head, exponential tail behind it.
  // along: 0..1 around the circle; count: comets per turn; phase: integrated flow; speed:
  // signed turns per unit of phase.
  float comet(float along, float count, float phase, float speed, float seed) {
    if (count < 0.5) return 0.0;
    float dir = speed < 0.0 ? -1.0 : 1.0;
    float f = fract(dir * along * count - phase * abs(speed) + seed);
    return pow(f, 26.0);
  }

  uniform vec3 uColor;
  uniform float uTime;
  uniform float uOpacity;
  uniform float uReveal;
  varying vec2 vUv;
  varying float vSeed;
  void main() {
    vec2 q = abs(vUv - 0.5) * 2.0;
    float sdf = max(q.x, q.y);
    float px = fwidth(sdf);
    float outline = 1.0 - smoothstep(0.16, 0.16 + px * 1.5, abs(sdf - 0.78));
    float centre = 1.0 - smoothstep(0.28, 0.28 + px * 1.5, sdf);
    // Smooth blink rather than an on/off step: it breathes instead of strobing.
    float blink = 0.55 + 0.45 * smoothstep(-0.4, 0.4, sin(uTime * (1.5 + vSeed * 3.0) + vSeed * 40.0));
    float energy = (outline * 0.55 + centre * blink * 0.7) * uOpacity * uReveal;
    gl_FragColor = vec4(uColor * energy, clamp(energy, 0.0, 1.0));
  }
`});this.padMesh=new qe(h,d),this.padMesh.frustumCulled=!1,this.padMesh.position.z=Cs,this.padMesh.renderOrder=2,this.hud.add(this.padMesh)}createLabels(){let t=Xh(this.layout),e={uColor:this.colors.primary,uHot:this.colors.accent,uTime:this.uTime};this.titleLabel=new Zh(t.title,e),this.telemetryLabel=new Zh(t.telemetry,e),this.hud.add(this.titleLabel.mesh,this.telemetryLabel.mesh),this.titleLabel.mesh.visible=this.config.labels,this.telemetryLabel.mesh.visible=this.config.labels}createParticles(){this.disposeParticles();let t=Gh[this.config.quality],e=this.renderer.getPixelRatio(),i=Hm(t.dust),n=new ft,s=new Float32Array(i.length*4),r=new Float32Array(i.length),o=new Float32Array(i.length);if(i.forEach((u,f)=>{s.set([u.x,u.y,u.z,u.seed],f*4),r[f]=u.kind,o[f]=u.stream??0}),n.setAttribute("position",new Ve(new Float32Array(i.length*3),3)),n.setAttribute("aDust",new Ve(s,4)),n.setAttribute("aKind",new Ve(r,1)),n.setAttribute("aStream",new Ve(o,1)),this.dustUniforms={uColor:this.colors.primary,uAlert:this.colors.alert,uTime:this.uTime,uSpeed:new W(1),uSize:new W(2.4),uStreamPhase:this.uStreamPhase,uPointer:new W(this.pointerLocal),uPointerAmt:new W(0),uPixelRatio:new W(e),uLevel:new W(0),uDistance:new W(wr),uOpacity:new W(.85)},this.dust=new Ei(n,this.additive({uniforms:this.dustUniforms,vertexShader:ng,fragmentShader:rg})),this.dust.frustumCulled=!1,this.dust.renderOrder=0,this.hud.add(this.dust),t.bokeh>0){let u=Vm(t.bokeh),f=new ft,g=new Float32Array(u.length*4),y=new Float32Array(u.length);u.forEach((m,p)=>{g.set([m.x,m.y,m.z,m.seed],p*4),y[p]=m.kind}),f.setAttribute("position",new Ve(new Float32Array(u.length*3),3)),f.setAttribute("aDust",new Ve(g,4)),f.setAttribute("aKind",new Ve(y,1)),this.bokehUniforms={uColor:this.colors.primary,uAlert:this.colors.alert,uTime:this.uTime,uSize:new W(72),uPixelRatio:new W(e),uLevel:new W(0),uDistance:new W(wr),uOpacity:new W(1)},this.bokeh=new Ei(f,this.additive({uniforms:this.bokehUniforms,vertexShader:sg,fragmentShader:og})),this.bokeh.frustumCulled=!1,this.bokeh.renderOrder=7,this.tilt.add(this.bokeh)}let a=t.sparks,l=new Float32Array(a*3),c=new Float32Array(a),h=new ft;h.setAttribute("position",new Ve(l,3).setUsage(bl)),h.setAttribute("aLife",new Ve(c,1).setUsage(bl)),this.sparkUniforms={uColor:this.colors.primary,uHot:this.colors.accent,uSize:new W(4.5),uPixelRatio:new W(e),uDistance:new W(wr)};let d=new Ei(h,this.additive({uniforms:this.sparkUniforms,vertexShader:ag,fragmentShader:lg}));d.frustumCulled=!1,d.renderOrder=6,this.hud.add(d),this.sparks={points:d,positions:l,velocities:new Float32Array(a*3),life:c,decay:new Float32Array(a),cursor:0}}disposeParticles(){for(let t of[this.dust,this.bokeh,this.sparks?.points??null])t&&(t.parent?.remove(t),t.geometry.dispose(),t.material.dispose());this.dust=null,this.bokeh=null,this.sparks=null}setupPointer(){if(typeof window>"u")return;let t=this.renderer.domElement,e=l=>{let c=t.getBoundingClientRect();if(c.width<=0||c.height<=0)return!1;let h=(l.clientX-c.left)/c.width*2-1,d=-((l.clientY-c.top)/c.height*2-1);this.pointer.set(Be.clamp(h,-1.2,1.2),Be.clamp(d,-1.2,1.2)),this.pointerSeenAt=this.elapsed,this.pointerInside=Math.abs(h)<=1&&Math.abs(d)<=1;let u=c.height/this.visibleHeight(),f=this.fitScale*this.config.scale*u,g=l.clientX-(c.left+c.width/2),y=l.clientY-(c.top+c.height/2);return this.hoverTarget=Math.hypot(g,y)<f*1.15?1:0,!0},i=l=>{if(e(l)&&this.drag.active){let c=performance.now(),h=l.clientX-this.drag.lastX,d=l.clientY-this.drag.lastY,u=Math.max(.008,(c-this.drag.lastT)/1e3);this.drag.lastX=l.clientX,this.drag.lastY=l.clientY,this.drag.lastT=c,this.drag.moved+=Math.abs(h)+Math.abs(d),this.dragOffset.x=Be.clamp(this.dragOffset.x+h*.0055,-1.35,1.35),this.dragOffset.y=Be.clamp(this.dragOffset.y+d*.0055,-.95,.95),this.dragVelocity.x=Be.lerp(this.dragVelocity.x,h*.0055/u,.35),this.dragVelocity.y=Be.lerp(this.dragVelocity.y,d*.0055/u,.35)}},n=l=>{if(l.button!==0)return;e(l);let c=performance.now();this.drag={active:!0,lastX:l.clientX,lastY:l.clientY,lastT:c,moved:0,downAt:c},this.dragVelocity.set(0,0)},s=()=>{this.drag.active&&(this.drag.active=!1,!(this.drag.moved>=6||performance.now()-this.drag.downAt>=350)&&(this.ping=1,this.hoveredPanel?this.focusPanel(this.hoveredPanel.id===this.focusedPanel?null:this.hoveredPanel.id):this.focusedPanel?this.focusPanel(null):this.hoverTarget>0?this.pulse():this.tap()))},r=l=>{let c=l.deltaMode===1?l.deltaY*32:l.deltaY;this.zoomTarget=Be.clamp(this.zoomTarget-c*.0012,-.3,1),this.zoomAt=this.elapsed},o=()=>{this.onDoubleClick?.()},a=()=>{this.hoverTarget=0,this.pointerInside=!1};window.addEventListener("pointermove",i,{passive:!0}),t.addEventListener("pointerdown",n),window.addEventListener("pointerup",s),t.addEventListener("dblclick",o),t.addEventListener("pointerleave",a),t.addEventListener("wheel",r,{passive:!0}),this.removeListeners.push(()=>t.removeEventListener("wheel",r),()=>window.removeEventListener("pointermove",i),()=>t.removeEventListener("pointerdown",n),()=>window.removeEventListener("pointerup",s),()=>t.removeEventListener("dblclick",o),()=>t.removeEventListener("pointerleave",a))}setupEnvironment(){if(typeof window>"u")return;this.windowActive=typeof document>"u"||!document.hidden&&document.hasFocus(),this.online=typeof navigator>"u"||navigator.onLine!==!1;let t=a=>{if(a.key==="Escape"){this.focusedPanel&&this.focusPanel(null);return}a.repeat||a.ctrlKey||a.metaKey||a.altKey||this.keystroke()},e=()=>{this.windowActive||(this.windowActive=!0,this.spawnShockwave(.35),this.flash=Math.max(this.flash,.45))},i=()=>{this.windowActive=!1},n=()=>{document.hidden?i():e()},s=()=>{this.online=!0,this.signal("success","UPLINK RESTORED")},r=()=>{this.online=!1,this.signal("error","UPLINK LOST")},o=a=>{a.beta===null||a.gamma===null||(this.gyroBase||(this.gyroBase={beta:a.beta,gamma:a.gamma}),this.gyroBase.beta+=(a.beta-this.gyroBase.beta)*.01,this.gyroBase.gamma+=(a.gamma-this.gyroBase.gamma)*.01,this.gyro.set(Be.clamp((a.gamma-this.gyroBase.gamma)/25,-1,1),Be.clamp((a.beta-this.gyroBase.beta)/25,-1,1)),this.gyroAt=this.elapsed)};window.addEventListener("keydown",t),window.addEventListener("focus",e),window.addEventListener("blur",i),document.addEventListener("visibilitychange",n),window.addEventListener("online",s),window.addEventListener("offline",r),window.addEventListener("deviceorientation",o),this.removeListeners.push(()=>window.removeEventListener("keydown",t),()=>window.removeEventListener("focus",e),()=>window.removeEventListener("blur",i),()=>document.removeEventListener("visibilitychange",n),()=>window.removeEventListener("online",s),()=>window.removeEventListener("offline",r),()=>window.removeEventListener("deviceorientation",o))}setupFontReload(){if(typeof document>"u"||!document.fonts)return;let t=()=>{this.titleLabel.invalidate(),this.telemetryLabel.invalidate();for(let e of this.panels)e.invalidate()};document.fonts.addEventListener("loadingdone",t),this.removeListeners.push(()=>document.fonts.removeEventListener("loadingdone",t)),document.fonts.ready.then(t)}visibleHeight(){return 2*Math.tan(Be.degToRad(this.camera.fov)/2)*wr}computeFit(t=!1){let e=this.camera.aspect||1;if(!t&&e===this.lastAspect)return;this.lastAspect=e;let i=this.visibleHeight(),n=i*e,s=e>=1.05?"wide":"stacked";if(!this.config.labels&&!this.config.panels?this.fitScale=.31*Math.min(i,n):s==="wide"?this.fitScale=Math.min(.31*i,n/5.8):this.fitScale=Math.min(.3*n,i/4.6),t||s!==this.layout||!this.traceMesh){this.layout=s,this.buildTraces([...this.circuitTraces,...Om(s)]);let r=Xh(s);this.titleLabel.applyPlacement(r.title),this.telemetryLabel.applyPlacement(r.telemetry)}this.syncPanels(Sg(s,i/(2*this.fitScale)))}resetCamera(){this.camera.position.set(0,0,wr-this.zoom*MM),this.camera.up.set(0,1,0),this.camera.lookAt(0,0,0)}startAnimation(){let t=Ri(),e=i=>{if(this.disposed||(this.animationFrameId=requestAnimationFrame(e),!t(i)))return;let n=this.lastFrameTime===0?1/60:Math.min((i-this.lastFrameTime)/1e3,.05);this.lastFrameTime=i,this.update(n),this.composer.render(n)};this.animationFrameId=requestAnimationFrame(e)}stopAnimation(){this.animationFrameId!==null&&(cancelAnimationFrame(this.animationFrameId),this.animationFrameId=null)}readAudio(t){let e=this.audio?.getFrequencyData()??new Uint8Array(0),i=this.audio?.getAudioContext?.()?.sampleRate??48e3,n=this.analyzer.analyze(e,i,t*1e3);return this.state==="speaking"&&!n.active?this.silentSpeech+=t:this.silentSpeech=0,this.silentSpeech>_M?(Um(this.elapsed,48e3,this.syntheticSpectrum),n=this.syntheticAnalyzer.analyze(this.syntheticSpectrum,48e3,t*1e3)):this.state!=="speaking"&&this.syntheticAnalyzer.reset(),!n.active&&this.elapsed-this.externalLevelAt<.25&&(n={...n,level:Math.max(n.level,this.externalLevel)}),n}update(t){this.elapsed+=t;let e=this.elapsed;this.uTime.value=e,this.fps=Kt(this.fps,1/Math.max(t,.001),2,t),this.resetCamera(),this.computeFit(),this.syncComposerSize();let i=this.readAudio(t);this.lastFrame=i;let n=this.config.reactivity,s=this.state==="speaking"?1:.7,r=i.level*n*s;this.drive=Kt(this.drive,r,r>this.drive?30:9,t);let o=this.drive;for(let R=0;R<cn;R++)this.spectrumData[R]=Math.round(Ii((i.spectrum[R]??0)*s)*255);this.spectrumTexture.needsUpdate=!0,i.onset>0&&n>0&&(this.spawnShockwave(.1+i.onset*.22*Math.min(1.5,n)),this.spawnSparks(Math.round(4+i.onset*16*Math.min(1.5,n)),i),this.glitch=Math.max(this.glitch,i.onset*.22),this.aberrationKick=Math.max(this.aberrationKick,i.onset*.8));let a=Ng[this.state],l=this.mood;for(let R of Object.keys(a))l[R]=Kt(l[R],a[R],R==="spin"?2.2:3.5,t);this.glitch*=Math.exp(-t*7),this.aberrationKick*=Math.exp(-t*5),this.flash*=Math.exp(-t*4),this.hover=Kt(this.hover,this.hoverTarget,6,t),this.typing*=Math.exp(-t*2.4),this.burst*=Math.exp(-t*1.7),this.alertMix*=Math.exp(-t*1.1),this.ping*=Math.exp(-t*3.2),this.press=Kt(this.press,this.drag.active?1:0,18,t);let c=this.windowActive||this.state!=="idle"||o>.05||this.elapsed-this.pointerSeenAt<3;this.attention=Kt(this.attention,c?1:.7,c?5:1.2,t);let h=tu(e/1.4),d=.6+l.glow*.55+this.hover*.12,u=this.config.intensity*this.attention;this.uRunnerPhase.value+=t*(.18+l.chase*.5+o*.9+this.typing*.9+this.burst*1.4)*this.config.rotationSpeed,this.uWavePhase.value+=t*(1.1+o*7+l.chase*2),this.uWaveAmp.value=Kt(this.uWaveAmp.value,.1+o*.55+l.chase*.12,6,t),this.streamDirection=Kt(this.streamDirection,l.flow>=0?1:-1,2,t),this.uStreamPhase.value+=t*(.05+o*.3+Math.abs(l.flow)*.04)*this.streamDirection,this.updateTilt(t),this.updatePointerLocal(t),this.updateDepth(t),this.updatePointerFeedback(t);let f=1+Math.sin(e*.8)*.004+o*.014;this.hud.scale.setScalar(this.fitScale*this.config.scale*(.86+.14*h)*f);let g=l.spin*this.config.rotationSpeed*(1+this.typing*.5),y=this.pointerLocal.length(),m=Math.max(l.meter*(.75+.25*Math.sin(e*1.4)),Math.min(1,o*1.2));for(let R of this.rings){if(R.angle+=R.spec.speed*g*t,R.spec.gyroTilt>0){let H=e*R.spec.gyroSpeed*this.config.rotationSpeed+R.spec.radius*3;R.mesh.rotation.set(R.spec.gyroTilt*Math.cos(H),R.spec.gyroTilt*Math.sin(H),R.angle)}else R.mesh.rotation.z=R.angle;let F=tu((e-R.spec.bootDelay)/.9);R.uniforms.uReveal.value=F;let X=this.pointerInfluence*Math.exp(-Math.pow((y-R.spec.radius)/.07,2));R.uniforms.uGain.value=(d+o*R.spec.audioGain*.6+X*.8)*Math.sqrt(u),R.mesh.position.z=R.spec.z*this.depthScale,R.spec.meter&&(R.uniforms.uMeterValue.value=m,R.uniforms.uChase.value=l.chase)}this.reactorAngle+=.035*g*t,this.reactorMesh.rotation.z=this.reactorAngle;let p=this.reactorUniforms;p.uRotation.value=this.reactorAngle,p.uReactivity.value=n,p.uLevel.value=o,p.uFocus.value=l.focus*(1+o*.012),p.uBoot.value=Ii((e-.2)/1.1),p.uGain.value=(.64+l.glow*.42+this.hover*.3+this.flash*.6)*Math.sqrt(u),p.uPointerAngle.value=Math.atan2(this.pointerLocal.y,this.pointerLocal.x),p.uPointerNear.value=this.pointerInfluence*Math.exp(-Math.pow((y-.9)/.35,2)),this.globe.rotation.y+=t*(.12+l.chase*.9+o*.4)*this.config.rotationSpeed,this.globeUniforms.uLevel.value=o,this.globeUniforms.uReveal.value=Ii((e-.3)/1.2),this.globeUniforms.uOpacity.value=(.38+l.glow*.15)*Math.sqrt(u);let x=Ii((e-.5)/1.2),E=l.core*(.5+.5*Math.sin(e*6.2));for(let R of this.lattice){let F=R.speed*(1+l.chase*6+o*3+this.typing*1.5)*this.config.rotationSpeed;R.lines.rotateOnAxis(R.axis,F*Math.PI*2*t),R.uniforms.uOpacity.value=R.opacity*x*(.6+l.glow*.5+o*.9+this.flash)*Math.sqrt(u),R.uniforms.uHeat.value=o*.9+E*.45+this.flash,R.uniforms.uSwell.value=o*.2+E*.05+this.flash*.12}this.latticeGroup.position.z=.12*this.depthScale;let _=l.core*(.5+.5*Math.sin(e*6.2)),T=(1+_*1.4+o*2.2+this.flash*2)*h*u;this.coreUniforms.uCore.value=T,this.coreMesh.scale.setScalar(1+o*.5+_*.25),this.sweepAngle-=t*2.2;let w=this.fxUniforms;w.uCore.value=T*.55,w.uSweep.value=l.sweep*h,w.uSweepAngle.value=this.sweepAngle,w.uHover.value=this.hover,w.uLevel.value=o,this.updateWaves(t);let v=Ii((e-.8)/1.1);this.flowPhase+=t*(.35+Math.abs(l.flow)*.55+o*1.8+this.typing*1.2+this.burst*2.5);let S=this.traceUniforms;S.uFlow.value=l.flow>=0?1:-1,S.uFlowPhase.value=this.flowPhase,S.uPulse.value=(.25+Math.abs(l.flow)*.35+o*.9+l.chase*.3+this.typing*.5+this.burst*1.2)*Math.sqrt(u),S.uReveal.value=v,this.padUniforms.uReveal.value=v,this.traceMesh&&(this.traceMesh.position.z=Cs*(this.depthScale-1)),this.padMesh&&(this.padMesh.position.z=Cs*this.depthScale);for(let{uniforms:R}of this.crosshairs)R.uReveal.value=tu((e-.15)/1.2);let I=Ii((e-.9)/.5);for(let R of this.markers)R.uniforms.uOpacity.value=R.spec.opacity*I*(.85+d*.15),R.uniforms.uLevel.value=o,R.mesh.position.z=R.spec.z*this.depthScale;this.updateTracker(t),this.titleLabel.mesh.position.z=.35*this.depthScale,this.telemetryLabel.mesh.position.z=.35*this.depthScale,this.updateLabels(t,i,e),this.updatePanels(t,i,e,(.75+l.glow*.3)*Math.sqrt(u));let C=this.gridUniforms;C.uOpacity.value=Ii((e-1)/1.4)*(.55+l.glow*.5)*Math.sqrt(u),C.uLevel.value=o,C.uPointerX.value=this.pointerLocal.x,C.uPointerAmt.value=this.pointerInside?this.pointerInfluence:0,this.dustUniforms.uSpeed.value=l.dust*this.config.rotationSpeed+o*1.5,this.dustUniforms.uLevel.value=o,this.dustUniforms.uPointerAmt.value=this.pointerInfluence,this.dustUniforms.uOpacity.value=.85*h,this.bokeh&&(this.bokehUniforms.uLevel.value=o,this.bokehUniforms.uOpacity.value=h),this.updateSparks(t),this.backdropUniforms.uLevel.value=o,this.backdropUniforms.uResolution.value.copy(this.drawingBufferSize);let U=Gh[this.config.quality];this.bloomPass.strength=(.38+l.glow*.3+o*.7+this.flash*.6)*u*U.bloomScale,this.bloomPass.radius=.34+o*.12,this.bloomPass.threshold=.2;let k=this.hologramPass.uniforms;k.uTime.value=e,k.uAberration.value=4e-4+this.aberrationKick*.003,k.uGlitch.value=this.glitch,k.uGrain.value=U.grain?.008:0,k.uVignette.value=this.config.backdrop?.35:0;let O=Math.sin(e*.73)>.995?.9:1;k.uFlicker.value=(.988+.012*Math.sin(e*47))*O,k.uAlert.value.copy(this.colors.alert.value),k.uAlertMix.value=Math.min(.85,this.alertMix)}updateTilt(t){this.drag.active||(this.dragVelocity.x+=(-7*this.dragOffset.x-3.6*this.dragVelocity.x)*t,this.dragVelocity.y+=(-7*this.dragOffset.y-3.6*this.dragVelocity.y)*t,this.dragOffset.addScaledVector(this.dragVelocity,t),this.dragOffset.x=Be.clamp(this.dragOffset.x,-1.5,1.5),this.dragOffset.y=Be.clamp(this.dragOffset.y,-1.1,1.1));let e=this.config.parallax,i=Ii(1-(this.elapsed-this.pointerSeenAt-4)/2),n=this.elapsed,s=Math.sin(n*.31)*.035,r=Math.cos(n*.27)*.025,o=Ii(1-(this.elapsed-this.gyroAt-1)),a=(this.pointer.x*.36*i+this.gyro.x*.3*o+s)*e+this.dragOffset.x,l=(-this.pointer.y*.26*i+this.gyro.y*.22*o+r)*e+this.dragOffset.y;this.tiltCurrent.x=Kt(this.tiltCurrent.x,a,this.drag.active?16:5,t),this.tiltCurrent.y=Kt(this.tiltCurrent.y,l,this.drag.active?16:5,t),this.tilt.rotation.set(this.tiltCurrent.y,this.tiltCurrent.x,0)}updatePointerLocal(t){let e=this.elapsed-this.pointerSeenAt<2.5;if(this.pointerInfluence=Kt(this.pointerInfluence,e?1:0,e?4:1.5,t),!e)return;this.hud.updateWorldMatrix(!0,!1),this.raycaster.setFromCamera(this.pointer,this.camera);let i=this.scratch3.set(0,0,1).transformDirection(this.hud.matrixWorld),n=new P().setFromMatrixPosition(this.hud.matrixWorld);this.hudPlane.setFromNormalAndCoplanarPoint(i,n);let s=this.raycaster.ray.intersectPlane(this.hudPlane,n);s&&(s.applyMatrix4(this.scratchMatrix.copy(this.hud.matrixWorld).invert()),this.pointerLocal.set(s.x,s.y))}updateDepth(t){this.elapsed-this.zoomAt>8&&(this.zoomTarget=Kt(this.zoomTarget,0,1.2,t)),this.zoom=Kt(this.zoom,this.zoomTarget,6,t);let e=Math.min(1,Math.hypot(this.tiltCurrent.x,this.tiltCurrent.y)/.9),i=this.config.depth*(1+Math.max(0,this.zoom)*.9+e*.8);this.depthScale=Kt(this.depthScale,i,5,t)}updatePointerFeedback(t){let e=null;if(this.config.panels&&this.pointerInside&&this.pointerInfluence>.05){this.raycaster.setFromCamera(this.pointer,this.camera);let r=1/0;for(let o of this.panels){let a=this.raycaster.intersectObject(o.mesh,!1)[0];a&&a.distance<r&&(r=a.distance,e=o)}}e!==this.hoveredPanel&&(this.hoveredPanel=e,this.renderer.domElement.style.cursor=e?"pointer":"");let i=this.pointerPrevious.distanceTo(this.pointerLocal);this.pointerPrevious.copy(this.pointerLocal),this.pointerSpeed=Kt(this.pointerSpeed,i<4?i/Math.max(t,.001):0,10,t),this.pointerInside&&this.pointerSpeed>3.2&&this.pointerInfluence>.5&&this.spawnSparksAt(this.pointerLocal.x,this.pointerLocal.y,1,.25),this.over=Kt(this.over,e||this.hoverTarget>0?1:0,10,t);let n=this.reticleUniforms,s=this.pointerInside?this.pointerInfluence:0;n.uOpacity.value=Kt(n.uOpacity.value,s*.9,8,t),n.uPress.value=this.press,n.uPing.value=this.ping,n.uOver.value=this.over,this.reticle.position.set(this.pointerLocal.x,this.pointerLocal.y,0)}updatePanels(t,e,i,n){if(this.panels.length===0)return;let s=this.focusedPanel;for(let o of this.panels)o.update(t,{hovered:o===this.hoveredPanel,focused:o.id===s,dimmed:s!==null&&o.id!==s,depth:this.depthScale,time:i,gain:n});if(!this.config.panels)return;let r=cn/Ol;for(let o=0;o<Ol;o++){let a=0;for(let l=Math.floor(o*r);l<Math.floor((o+1)*r);l++)a=Math.max(a,e.spectrum[l]??0);this.panelBars[o]=a,this.panelPeaks[o]=Math.max(a,this.panelPeaks[o]-t*.45)}if(Math.floor(i)!==this.fpsShownAt&&(this.fpsShownAt=Math.floor(i),this.fpsShown=Math.round(this.fps)),this.panelClock+=t,!(this.panelClock<1/20)){this.panelClock=0;for(let o of this.panels)switch(o.id){case"spectrum":{let a={bars:this.panelBars,peaks:this.panelPeaks,db:e.db,hz:e.peakHz,active:e.active};o.draw(wg(a),(l,c,h)=>Tg(l,c,h,a));break}case"waveform":{let a=e.active?`live|${Math.floor(i*20)}`:"idle";o.draw(a,(l,c,h)=>Eg(l,c,h,{spectrum:e.spectrum,level:e.level,time:i,active:e.active}));break}case"systems":{let a=[{label:"CORE",value:kg[this.state],hot:this.state!=="idle"},{label:"VOICE",value:e.active?"LIVE":"SILENT",hot:e.active},...this.statuses.values(),{label:"UPLINK",value:this.online?"ONLINE":"OFFLINE",hot:this.online},{label:"RENDER",value:`${this.fpsShown} FPS`,hot:!1}],l=a.map(c=>`${c.label}:${c.value}:${c.hot?1:0}`).join("|");o.draw(l,(c,h,d)=>Ag(c,h,d,a));break}case"log":{let a=this.logLines[this.logLines.length-1],l=`${a?.id??0}|${Jh(a,i)}`;o.draw(l,(c,h,d)=>Rg(c,h,d,this.logLines,i));break}case"tracking":{let a={x:this.pointerLocal.x,y:this.pointerLocal.y,active:this.pointerInside&&this.pointerInfluence>.3,yaw:this.tiltCurrent.x,pitch:this.tiltCurrent.y,zoom:1+this.zoom};o.draw(Cg(a),(l,c,h)=>Pg(l,c,h,a));break}case"chrono":{let a=new Date;o.draw(`${Math.floor(a.getTime()/1e3)}`,(l,c,h)=>Ig(l,c,h,a,i));break}}}}updateTracker(t){let e=this.elapsed-this.pointerSeenAt<2.5&&this.pointer.lengthSq()>4e-4?1:0,i=this.tracker.uniforms;i.uOpacity.value=Kt(i.uOpacity.value,e*.95,5,t);let n=this.camera.aspect||1,s=Math.atan2(this.pointer.y,this.pointer.x*n),r=this.tracker.mesh,o=Math.atan2(r.position.y,r.position.x),a=s-o;a=Math.atan2(Math.sin(a),Math.cos(a));let l=o+a*(1-Math.exp(-8*t));r.position.set(Math.cos(l)*1.43,Math.sin(l)*1.43,.12),r.rotation.z=l-Math.PI/2}updateLabels(t,e,i){if(!this.config.labels)return;let n=Ii((i-.9)/.9),s=this.stateText.read(i);this.titleLabel.update(`${this.config.title}|${s}|${n.toFixed(2)}|${this.titleLabel.align}`,(l,c,h)=>{xg(l,c,h,this.titleLabel.align,{title:this.config.title,state:s,subtitle:"VOICE INTERFACE  \xB7  ONLINE",reveal:n})});let r=Ii((i-.85)/.3);if(this.titleLabel.material.uniforms.uOpacity.value=r,this.telemetryLabel.material.uniforms.uOpacity.value=Ii((i-1.2)/.4),this.telemetryClock+=t,this.telemetryClock<1/12)return;this.telemetryClock=0;let o=cn/eu;for(let l=0;l<eu;l++){let c=0;for(let h=Math.floor(l*o);h<Math.floor((l+1)*o);h++)c=Math.max(c,e.spectrum[h]??0);this.telemetryBars[l]=c}let a={db:e.db,hz:e.peakHz,uptimeSeconds:i,bars:this.telemetryBars,active:e.active};this.telemetryLabel.update(`${_g(a)}|${this.telemetryLabel.align}`,(l,c,h)=>{bg(l,c,h,this.telemetryLabel.align,a)})}spawnShockwave(t){let e=this.waves[0];for(let i of this.waves)i.strength<e.strength&&(e=i);e.radius=.8,e.strength=Math.min(1.2,t),e.width=.012,e.speed=1.4+t*1.1}updateWaves(t){let e=this.fxUniforms.uWaves.value;this.waves.forEach((i,n)=>{i.strength>.001&&(i.radius+=i.speed*t,i.speed*=Math.exp(-t*.6),i.width+=t*.025,i.strength*=Math.exp(-t*2.2),i.radius>3.8&&(i.strength=0)),e[n].set(i.radius,i.strength,i.width,0)})}spawnSparks(t,e){let i=this.sparks;if(!i)return;let n=i.life.length;for(let s=0;s<t;s++){let r=Math.random();if(e){let d=Math.floor(Math.random()*cn),u=Math.floor(Math.random()*cn);r=((e.spectrum[d]??0)>=(e.spectrum[u]??0)?d:u)/cn}let o=Math.PI/2+(Math.random()<.5?-1:1)*r*Math.PI,a=.9+(Math.random()-.5)*.12,l=i.cursor;i.cursor=(i.cursor+1)%n,i.positions[l*3]=Math.cos(o)*a,i.positions[l*3+1]=Math.sin(o)*a,i.positions[l*3+2]=(Math.random()-.5)*.08;let c=.5+Math.random()*1.3,h=(Math.random()-.5)*.6;i.velocities[l*3]=Math.cos(o)*c-Math.sin(o)*h,i.velocities[l*3+1]=Math.sin(o)*c+Math.cos(o)*h,i.velocities[l*3+2]=(Math.random()-.3)*.4,i.life[l]=1,i.decay[l]=.8+Math.random()*1.2}}spawnSparksAt(t,e,i,n){let s=this.sparks;if(!s)return;let r=s.life.length;for(let o=0;o<i;o++){let a=Math.random()*Math.PI*2,l=n*(.4+Math.random()*.9),c=s.cursor;s.cursor=(s.cursor+1)%r,s.positions[c*3]=t,s.positions[c*3+1]=e,s.positions[c*3+2]=.04,s.velocities[c*3]=Math.cos(a)*l,s.velocities[c*3+1]=Math.sin(a)*l,s.velocities[c*3+2]=(Math.random()-.3)*.3,s.life[c]=1,s.decay[c]=1.3+Math.random()*1.6}}updateSparks(t){let e=this.sparks;if(!e)return;let i=Math.exp(-t*1.6),n=!1;for(let s=0;s<e.life.length;s++)if(!(e.life[s]<=0)){n=!0,e.life[s]=Math.max(0,e.life[s]-t*e.decay[s]);for(let r=0;r<3;r++){let o=s*3+r;e.positions[o]=e.positions[o]+e.velocities[o]*t,e.velocities[o]=e.velocities[o]*i}}n&&(e.points.geometry.getAttribute("position").needsUpdate=!0,e.points.geometry.getAttribute("aLife").needsUpdate=!0)}syncComposerSize(){let t=this.renderer.getDrawingBufferSize(this.scratch);if(t.equals(this.drawingBufferSize))return;this.drawingBufferSize.copy(t);let e=this.renderer.getSize(this.scratch);this.composer.setPixelRatio(this.renderer.getPixelRatio()),this.composer.setSize(e.x,e.y),this.hologramPass.uniforms.uResolution.value.copy(this.drawingBufferSize);let i=this.renderer.getPixelRatio();this.dustUniforms.uPixelRatio.value=i,this.sparkUniforms.uPixelRatio.value=i,this.globeUniforms.uPixelRatio.value=i,this.bokeh&&(this.bokehUniforms.uPixelRatio.value=i)}setState(t){t!==this.state&&(this.state=t,this.stateText.set(zg[t],this.elapsed),this.glitch=Math.max(this.glitch,.5),this.aberrationKick=Math.max(this.aberrationKick,.6),this.spawnShockwave(.3),t!=="speaking"&&(this.silentSpeech=0),this.log(`CORE > ${kg[t]}`))}getState(){return this.state}pulse(){this.spawnShockwave(.75),this.spawnSparks(26,this.lastFrame),this.glitch=Math.max(this.glitch,.35),this.aberrationKick=1,this.flash=1}triggerPulse(){this.pulse()}tap(){this.spawnSparksAt(this.pointerLocal.x,this.pointerLocal.y,10,.9),this.glitch=Math.max(this.glitch,.12),this.aberrationKick=Math.max(this.aberrationKick,.35)}keystroke(){this.typing=Math.min(1,this.typing+.2),this.spawnSparks(1,null)}signal(t,e){let i=Fg[t]??Fg.info;this.spawnShockwave(i.wave),this.spawnSparks(i.sparks,this.lastFrame),this.glitch=Math.max(this.glitch,i.glitch),this.aberrationKick=Math.max(this.aberrationKick,Math.min(1,i.glitch*1.5)),this.flash=Math.max(this.flash,i.flash),this.burst=Math.max(this.burst,i.burst),this.alertMix=Math.max(this.alertMix,i.alert),this.log(e??i.label)}log(t){let e=t.replace(/\s+/g," ").trim().toUpperCase().slice(0,48);if(!e)return;this.logLines.push({id:++this.logCounter,stamp:Qh(new Date),text:e,bornAt:this.elapsed}),this.logLines.length>wM&&this.logLines.shift();let i=this.panels.find(n=>n.id==="log");i&&(i.flash=1)}setStatus(t,e){if(!e){this.statuses.delete(t);return}this.statuses.set(t,{label:e.label.trim().toUpperCase().slice(0,12),value:e.value.trim().toUpperCase().slice(0,16),hot:e.hot===!0})}focusPanel(t){t!==null&&!this.panels.some(e=>e.id===t)||t!==this.focusedPanel&&(this.focusedPanel=t,this.glitch=Math.max(this.glitch,.15),this.spawnShockwave(.18))}setAudioLevels(t,e,i){this.externalLevel=Ii(t*.4+e*.45+i*.15),this.externalLevelAt=this.elapsed}onResize(t,e){t<=0||e<=0||(this.computeFit(!0),this.syncComposerSize())}setPalettePreset(t){this.config.palettePreset=t,this.config.color=wo(t),this.applyColors()}setColors(t){this.config.color={...this.config.color,...t},this.applyColors()}setIntensity(t){this.config.intensity=Math.max(0,t)}setReactivity(t){this.config.reactivity=Math.max(0,t)}setRotationSpeed(t){this.config.rotationSpeed=Math.max(0,t)}setParallax(t){this.config.parallax=Math.max(0,t)}setQuality(t){if(t===this.config.quality)return;this.config.quality=t,this.createParticles(),this.renderer.setPixelRatio(this.renderScale());let e=this.msaaSamples();for(let i of[this.composer.renderTarget1,this.composer.renderTarget2])i.samples=e,i.dispose();this.syncComposerSize()}renderScale(){let t=typeof window>"u"?1:window.devicePixelRatio||1;return this.config.quality==="high"?Math.min(2,Math.max(t,1.5)):this.config.quality==="medium"?Math.min(2,Math.max(t,1.25)):Math.min(t,1.5)}msaaSamples(){return this.config.quality==="low"?0:4}setBackdrop(t){this.config.backdrop=t,this.backdropMesh.visible=t}setLabels(t){this.config.labels=t,this.titleLabel.mesh.visible=t,this.telemetryLabel.mesh.visible=t,this.computeFit(!0)}setPanels(t){this.config.panels=t;for(let e of this.panels)e.mesh.visible=t;t||(this.focusedPanel=null,this.hoveredPanel=null,this.renderer.domElement.style.cursor=""),this.computeFit(!0)}setGrid(t){this.config.grid=t,this.gridMesh.visible=t}setDepth(t){this.config.depth=Be.clamp(t,0,2)}setTitle(t){this.config.title=t.trim().toUpperCase().slice(0,24)||"J.A.R.V.I.S."}setScale(t){this.config.scale=Be.clamp(t,.3,2.5)}getScale(){return this.config.scale}getConfig(){return{...this.config,color:{...this.config.color}}}getMesh(){return this.root}applyColors(){let t=this.config.color;this.colors.primary.value.set(t.primary),this.colors.secondary.value.set(t.secondary),this.colors.accent.value.set(t.accent),this.colors.alert.value.set(t.alert),this.colors.background.value.set(t.background),this.colors.backgroundGlow.value.set(t.backgroundGlow)}dispose(){if(this.disposed)return;this.disposed=!0,this.stopAnimation();for(let e of this.removeListeners)e();this.removeListeners.length=0,this.renderer.toneMapping=this.previousToneMapping,this.renderer.toneMappingExposure=this.previousToneMappingExposure,this.renderer.setPixelRatio(this.previousPixelRatio),this.camera.fov=this.previousCamera.fov,this.camera.position.copy(this.previousCamera.position),this.camera.quaternion.copy(this.previousCamera.quaternion),this.camera.updateProjectionMatrix(),this.scene.remove(this.root),this.renderer.domElement.style.cursor="";for(let e of this.panels)e.dispose();this.titleLabel.dispose(),this.telemetryLabel.dispose();let t=new Set;this.root.traverse(e=>{let i=e;i.geometry?.dispose();let n=i.material;Array.isArray(n)?n.forEach(s=>t.add(s)):n&&t.add(n)}),t.forEach(e=>e.dispose()),this.spectrumTexture.dispose(),this.composer.dispose(),this.renderPass.dispose(),this.bloomPass.dispose(),this.hologramPass.dispose(),this.outputPass.dispose()}};var Bg=`
varying vec2 vUv;

void main() {
  vUv = uv;
  gl_Position = projectionMatrix * modelViewMatrix * vec4(position, 1.0);
}
`,Hg=`
uniform vec3 uColor1;
uniform vec3 uColor2;
uniform vec3 uAccent;
uniform float uSeed;
uniform float uAnimation;
uniform float uInputVolume;
uniform float uOutputVolume;
uniform float uVoice;
uniform float uSpin;
uniform float uOpacity;
uniform float uPixelRatio;
varying vec2 vUv;

// 3D simplex noise: Ashima Arts and Stefan Gustavson (MIT), github.com/ashima/webgl-noise.
vec4 permute(vec4 x) { return mod(((x * 34.0) + 1.0) * x, 289.0); }
vec4 taylorInvSqrt(vec4 r) { return 1.79284291400159 - 0.85373472095314 * r; }

float snoise(vec3 v) {
  const vec2 C = vec2(1.0 / 6.0, 1.0 / 3.0);
  const vec4 D = vec4(0.0, 0.5, 1.0, 2.0);
  vec3 i = floor(v + dot(v, C.yyy));
  vec3 x0 = v - i + dot(i, C.xxx);
  vec3 g = step(x0.yzx, x0.xyz);
  vec3 l = 1.0 - g;
  vec3 i1 = min(g.xyz, l.zxy);
  vec3 i2 = max(g.xyz, l.zxy);
  vec3 x1 = x0 - i1 + C.xxx;
  vec3 x2 = x0 - i2 + C.yyy;
  vec3 x3 = x0 - D.yyy;
  i = mod(i, 289.0);
  vec4 p = permute(permute(permute(
    i.z + vec4(0.0, i1.z, i2.z, 1.0))
    + i.y + vec4(0.0, i1.y, i2.y, 1.0))
    + i.x + vec4(0.0, i1.x, i2.x, 1.0));
  vec3 ns = (1.0 / 7.0) * D.wyz - D.xzx;
  vec4 j = p - 49.0 * floor(p * ns.z * ns.z);
  vec4 x_ = floor(j * ns.z);
  vec4 y_ = floor(j - 7.0 * x_);
  vec4 x = x_ * ns.x + ns.yyyy;
  vec4 y = y_ * ns.x + ns.yyyy;
  vec4 h = 1.0 - abs(x) - abs(y);
  vec4 b0 = vec4(x.xy, y.xy);
  vec4 b1 = vec4(x.zw, y.zw);
  vec4 s0 = floor(b0) * 2.0 + 1.0;
  vec4 s1 = floor(b1) * 2.0 + 1.0;
  vec4 sh = -step(h, vec4(0.0));
  vec4 a0 = b0.xzyw + s0.xzyw * sh.xxyy;
  vec4 a1 = b1.xzyw + s1.xzyw * sh.zzww;
  vec3 p0 = vec3(a0.xy, h.x);
  vec3 p1 = vec3(a0.zw, h.y);
  vec3 p2 = vec3(a1.xy, h.z);
  vec3 p3 = vec3(a1.zw, h.w);
  vec4 norm = taylorInvSqrt(vec4(dot(p0, p0), dot(p1, p1), dot(p2, p2), dot(p3, p3)));
  p0 *= norm.x;
  p1 *= norm.y;
  p2 *= norm.z;
  p3 *= norm.w;
  vec4 m = max(0.6 - vec4(dot(x0, x0), dot(x1, x1), dot(x2, x2), dot(x3, x3)), 0.0);
  m = m * m;
  return 42.0 * dot(m * m, vec4(dot(p0, x0), dot(p1, x1), dot(p2, x2), dot(p3, x3)));
}

// Hash without sine: Dave Hoskins (MIT), shadertoy.com/view/4djSRW.
float hash12(vec2 p) {
  vec3 p3 = fract(vec3(p.xyx) * 0.1031);
  p3 += dot(p3, p3.yzx + 33.33);
  return fract((p3.x + p3.y) * p3.z);
}

void main() {
  // The disc swells a little with the microphone (and a kick).
  vec2 p = (vUv * 2.0 - 1.0) / (0.95 + 0.05 * uInputVolume);
  float r = length(p);
  float aa = fwidth(r) * 1.5;
  float mask = 1.0 - smoothstep(1.0 - aa, 1.0, r);
  if (mask <= 0.0) discard;

  // A sphere: the colour sits on its surface, as through a lens, crowding toward the rim.
  float z = sqrt(max(0.0, 1.0 - r * r));
  vec3 n = vec3(p, z);
  float turn = uAnimation * 0.1;
  vec2 q = mat2(cos(turn), -sin(turn), sin(turn), cos(turn)) * p * 1.7 / (1.0 + z) + uSeed;

  // A couple of big, soft shapes that flow: one field bent by another, harder as it speaks.
  float t = uAnimation * 0.25;
  vec2 w = vec2(snoise(vec3(q * 0.55, t)), snoise(vec3(q * 0.55 + vec2(7.3, 1.9), t + 2.7)));
  float tone = snoise(vec3(q * 0.5 + (mix(0.25, 0.55, uOutputVolume) + 0.3 * uVoice) * w, t * 1.2 + 4.0)) * 0.5 + 0.5;
  float mixer = snoise(vec3(q * 0.45 - w * 0.4 + 3.1, t * 0.8 + 9.0)) * 0.5 + 0.5;

  // Mostly hue, as in ElevenLabs' orbs: big soft blends of the darker colour, the lighter one and
  // the accent; broad, gentle folds below and a little pale light on top.
  bool swap = dot(uColor1, vec3(0.2126, 0.7152, 0.0722)) > dot(uColor2, vec3(0.2126, 0.7152, 0.0722));
  vec3 darker = swap ? uColor2 : uColor1;
  vec3 lighter = swap ? uColor1 : uColor2;
  vec3 base = mix(darker, lighter, smoothstep(0.05, 0.95, mixer));
  base = mix(base, uAccent, smoothstep(-0.25, 0.55, w.y) * 0.85);
  vec3 deep = mix(darker, darker * darker, 0.5) * 0.8;
  vec3 pale = mix(lighter, vec3(1.0), 0.4);
  vec3 color = mix(deep, base, smoothstep(0.0, 0.65, tone));
  color = mix(color, pale, smoothstep(0.72, 1.0, tone) * 0.45);

  // Lit from above and to the right, with a soft sheen; on the shadow side the rim catches a
  // cool sky light, lavender-blue, as on ElevenLabs' orbs.
  vec3 sun = normalize(vec3(0.45, 0.55, 0.7));
  float light = max(dot(n, sun), 0.0);
  color *= 0.68 + 0.42 * light;
  color += pale * pow(max(dot(reflect(-sun, n), vec3(0.0, 0.0, 1.0)), 0.0), 6.0) * 0.12;
  vec3 sky = vec3(0.55, 0.62, 1.0);
  color = mix(color, mix(pale, sky, 0.6), pow(1.0 - z, 2.5) * mix(0.05, 0.35, smoothstep(0.2, -0.8, dot(n.xy, sun.xy))));
  color *= 1.0 + 0.06 * uInputVolume;

  // With the voice, a bright crescent, white going sky-blue, sweeps round inside the rim, its edge wavering.
  float band = snoise(vec3(p * 0.9, uSpin * 0.4)) * 0.5 + 0.5;
  float arc = cos(atan(p.y, p.x) - uSpin) * 0.5 + 0.5;
  float ring = smoothstep(0.35, mix(0.55, 0.85, band), r) * (1.0 - smoothstep(mix(0.7, 0.95, band), 1.0, r));
  float glint = pow(arc * ring * min(uVoice * 4.0, 1.0), 5.0);
  color += mix(sky, vec3(1.0), glint) * glint * 0.5;

  // Graded like a photo: richer colour, a touch more contrast.
  color = max(mix(vec3(dot(color, vec3(0.2126, 0.7152, 0.0722))), color, 1.15), 0.0);
  gl_FragColor = vec4(color, mask * uOpacity);
  #include <colorspace_fragment>
  gl_FragColor.rgb = clamp((gl_FragColor.rgb - 0.5) * 1.06 + 0.5, 0.0, 1.0);

  // Film grain, one CSS pixel a grain, on the colour as it's shown.
  gl_FragColor.rgb += (hash12(floor(gl_FragCoord.xy / uPixelRatio)) - 0.5) * 0.07;
}
`;var Pn={eleven:["#cadcfc","#a0b9d1"],sand:["#f6e7d8","#e0cfc2"],silver:["#e5e7eb","#9ca3af"],ocean:["#1e6fd9","#7cc4ff"],sunset:["#f97316","#fcd34d"],mint:["#10b981","#a7f3d0"],violet:["#7c3aed","#c4b5fd"],rose:["#e11d48","#fda4af"]},TM=.66,EM=.92,iu=t=>Math.min(1,Math.max(0,t));function Vg([t,e]){let i=c=>new L(c).convertLinearToSRGB().getHSL({h:0,s:0,l:0}),[n,s]=[i(t),i(e)],{h:r,s:o,l:a}=n.s>=s.s?n:s,l=(EM-r+1.5)%1-.5;return`#${new L().setHSL(r+Math.sign(l)*Math.min(Math.abs(l),.1*o),Math.min(1,o*1.1),a).convertSRGBToLinear().getHexString()}`}function AM(t,e,i){let[n,s]=t==="idle"?[0,.3]:t==="listening"?[.25+.75*i,.45]:t==="speaking"?[.65+Math.sin(e*4.8)*.22,.45+.55*i]:[.38+.07*Math.sin(e*.7)+.05*Math.sin(e*2.1)*Math.sin(e*.37+1.2),.48+.12*Math.sin(e*1.05+.6)];return[iu(n),iu(s)]}function RM(t){let e=Math.floor(t.length/4);if(!e)return 0;let i=0;for(let n=0;n<e;n++)i+=t[n]??0;return iu(i/e/255*1.5)}function Gg(t,e,i){let n=e*Math.min(i,1-i),s=r=>{let o=(r+t/30)%12;return Math.round(255*(i-n*Math.max(-1,Math.min(o-3,9-o,1)))).toString(16).padStart(2,"0")};return`#${s(0)}${s(8)}${s(4)}`}function nu(t=Math.random){let e=Math.floor(t()*360);return[Gg(e,.75,.5),Gg((e+30)%360,.85,.78)]}function CM([t,e],i){return{uColor1:{value:new L(t)},uColor2:{value:new L(e)},uAccent:{value:new L(i)},uSeed:{value:Math.random()*50},uAnimation:{value:0},uInputVolume:{value:0},uOutputVolume:{value:0},uOpacity:{value:0},uVoice:{value:0},uSpin:{value:0},uPixelRatio:{value:1}}}var su=class{scene;camera;renderer;mesh;material;config;audio;state="idle";accent;targets=[new L,new L,new L];uniforms;frameId=null;disposed=!1;input=0;output=0;voice=0;level=0;speed=.1;last=0;constructor(t,e,i,n={}){this.scene=t,this.camera=e,this.renderer=i,this.audio=n.audio;let s=n.palettePreset??"eleven";this.config={palettePreset:s,colors:[...n.colors??Pn[s]],fill:n.fill??TM},this.accent=Vg(this.config.colors),this.uniforms=CM(this.config.colors,this.accent),this.material=new ve({uniforms:this.uniforms,vertexShader:Bg,fragmentShader:Hg,transparent:!0,depthWrite:!1}),this.mesh=new qe(new Ct(2,2),this.material),this.scene.add(this.mesh),this.start()}start(){if(typeof requestAnimationFrame>"u")return;let t=Ri(),e=i=>{this.disposed||(this.frameId=requestAnimationFrame(e),t(i)&&(this.update(i),this.renderer.render(this.scene,this.camera)))};this.frameId=requestAnimationFrame(e)}fit(){let t=(this.camera.position.length()||1)*Math.tan(Be.degToRad(this.camera.fov/2));this.mesh.scale.setScalar(this.config.fill*t*Math.min(1,this.camera.aspect||1)),this.mesh.quaternion.copy(this.camera.quaternion)}update(t){let e=this.last?Math.min(.1,(t-this.last)/1e3):0;this.last=t;let i=t/1e3,n=this.uniforms;this.fit();let s=this.audio?RM(this.audio.getFrequencyData()):0;s<.01&&this.state==="speaking"&&(s=.3+.2*Math.sin(i*9)),this.level+=(s-this.level)*(s>this.level?.5:.12),n.uOpacity.value=Math.min(1,n.uOpacity.value+e*2);let[r,o]=AM(this.state,i,this.level);this.input+=(r-this.input)*.2,this.output+=(o-this.output)*.2;let a=this.state==="speaking"||this.state==="listening";this.voice+=((a?this.level:0)-this.voice)*.15,this.speed+=(.12+1.2*this.output**2+.8*this.voice-this.speed)*.12,n.uAnimation.value+=e*this.speed,n.uSpin.value+=e*(.6+2.4*this.voice),n.uVoice.value=this.voice,n.uInputVolume.value=this.input,n.uOutputVolume.value=this.output,n.uPixelRatio.value=this.renderer.getPixelRatio();let[l,c]=this.config.colors;n.uColor1.value.lerp(this.targets[0].set(l),.08),n.uColor2.value.lerp(this.targets[1].set(c),.08),n.uAccent.value.lerp(this.targets[2].set(this.accent),.08)}setState(t){this.state=t}setColors(t){this.config.colors=[t[0],t[1]],this.accent=Vg(this.config.colors)}setPalettePreset(t){this.config.palettePreset=t,this.setColors(Pn[t])}setFill(t){this.config.fill=Math.min(1,Math.max(.05,t))}getConfig(){return{...this.config,colors:[...this.config.colors]}}getMesh(){return this.mesh}dispose(){this.disposed||(this.disposed=!0,this.frameId!==null&&cancelAnimationFrame(this.frameId),this.frameId=null,this.scene.remove(this.mesh),this.mesh.geometry.dispose(),this.material.dispose())}};var Wg=class{instance;files;currentFileIndex=0;frequencyData;analyser=null;audioContext=null;streamSource=null;ownsStream=!1;sourceNode=null;highpassFilter=null;isHighpassEnabled=!1;highpassDefaults={frequency:1200,q:.85};lowpassFilters=[];maxLowpassStages=3;isLowpassEnabled=!1;lowpassDefaults={frequency:220,q:.85};constructor(t=[],e){this.files=t;let i=t[this.currentFileIndex];this.instance=new Audio(i||void 0),this.instance.preload=e?.preload||"auto",this.instance.crossOrigin="anonymous",this.frequencyData=new Uint8Array,e?.autoInitialize!==!1&&this.initialize()}initialize(){if(!(!this.instance||this.analyser))try{let t=new(window.AudioContext||window.webkitAudioContext);this.audioContext=t;let e=t.createMediaElementSource(this.instance),i=t.createAnalyser();this.sourceNode=e,this.analyser=i,i.fftSize=2048,i.smoothingTimeConstant=.35,i.minDecibels=-90,i.maxDecibels=-10,this.ensureHighpassFilter(),this.ensureLowpassFilters(),this.rebuildAudioGraph(),this.frequencyData=new Uint8Array(i.frequencyBinCount)}catch(t){rt.warn("Failed to initialize Web Audio API:",t)}}ensureHighpassFilter(){if(!this.audioContext||this.highpassFilter)return;let t=this.audioContext.createBiquadFilter();t.type="highpass",t.frequency.value=this.highpassDefaults.frequency,t.Q.value=this.highpassDefaults.q,this.highpassFilter=t}ensureLowpassFilters(){if(this.audioContext&&this.lowpassFilters.length!==this.maxLowpassStages)for(;this.lowpassFilters.length<this.maxLowpassStages;){let t=this.audioContext.createBiquadFilter();t.type="lowpass",t.frequency.value=this.lowpassDefaults.frequency,t.Q.value=this.lowpassDefaults.q,this.lowpassFilters.push(t)}}rebuildAudioGraph(){if(!this.audioContext||!this.analyser||!this.sourceNode)return;try{this.sourceNode.disconnect()}catch{}if(this.highpassFilter)try{this.highpassFilter.disconnect()}catch{}this.lowpassFilters.forEach(e=>{try{e.disconnect()}catch{}});try{this.analyser.disconnect()}catch{}let t=this.sourceNode;this.isHighpassEnabled&&this.highpassFilter&&(t.connect(this.highpassFilter),t=this.highpassFilter),this.isLowpassEnabled&&this.lowpassFilters.length>0&&this.lowpassFilters.forEach(e=>{t.connect(e),t=e}),t.connect(this.analyser),t.connect(this.audioContext.destination)}async play(){if(this.instance){if(this.analyser||this.initialize(),this.audioContext?.state==="suspended")try{await this.audioContext.resume()}catch(t){rt.warn("Failed to resume AudioContext:",t)}try{await this.instance.play()}catch(t){rt.warn("Audio playback failed:",t)}}}pause(){this.instance?.pause()}stop(){this.instance&&(this.instance.pause(),this.instance.currentTime=0)}next(){this.currentFileIndex=(this.currentFileIndex+1)%this.files.length;let t=this.files[this.currentFileIndex];t&&(this.loadAudioSource(t),this.play())}previous(){this.currentFileIndex=this.currentFileIndex===0?this.files.length-1:this.currentFileIndex-1;let t=this.files[this.currentFileIndex];t&&(this.loadAudioSource(t),this.play())}loadAudioSource(t){this.instance&&(this.instance.src=t)}async loadAudio(t){try{let e=new Blob([t],{type:"audio/mpeg"}),i=URL.createObjectURL(e);this.loadAudioSource(i),this.analyser||this.initialize(),(this.highpassFilter&&this.isHighpassEnabled||this.lowpassFilters.length>0&&this.isLowpassEnabled)&&this.rebuildAudioGraph()}catch(e){throw rt.error("Failed to load audio from ArrayBuffer:",e),e}}loadAudioFromBase64(t){try{let e=atob(t),i=new Array(e.length);for(let o=0;o<e.length;o++)i[o]=e.charCodeAt(o);let n=new Uint8Array(i),s=new Blob([n],{type:"audio/mp3"}),r=URL.createObjectURL(s);this.loadAudioSource(r)}catch(e){rt.error("Failed to load audio from base64:",e)}}getFrequencyData(){return this.analyser&&this.analyser.getByteFrequencyData(this.frequencyData),this.frequencyData}getAnalyser(){return this.analyser}getAudioContext(){return this.audioContext}getAudioElement(){return this.instance}setVolume(t){this.instance&&(this.instance.volume=Math.max(0,Math.min(1,t)))}getVolume(){return this.instance?.volume||0}async loadAudioFile(t){return new Promise((e,i)=>{if(!t||!t.type.startsWith("audio/")){i(new Error("Invalid audio file"));return}let n=URL.createObjectURL(t);this.loadAudioSource(n),this.instance.addEventListener("loadeddata",()=>{e()},{once:!0}),this.instance.addEventListener("error",()=>{URL.revokeObjectURL(n),i(new Error("Failed to load audio file"))},{once:!0})})}getCurrentTime(){return this.instance?.currentTime||0}setCurrentTime(t){this.instance&&(this.instance.currentTime=Math.max(0,Math.min(t,this.getDuration())))}getDuration(){return this.instance?.duration||0}formatTime(t){return isNaN(t)||!isFinite(t)?"0:00":`${Math.floor(t/60)}:${Math.floor(t%60).toString().padStart(2,"0")}`}isPlaying(){return this.instance?!this.instance.paused:!1}async togglePlayPause(){this.isPlaying()?this.pause():await this.play()}async connectMediaStream(t,e){if(!this.audioContext){let i=window.AudioContext||window.webkitAudioContext;this.audioContext=new i}this.audioContext&&this.audioContext.state==="suspended"&&await this.audioContext.resume(),this.streamSource&&this.streamSource.disconnect(),!this.analyser&&this.audioContext&&(this.analyser=this.audioContext.createAnalyser(),this.analyser.fftSize=2048,this.analyser.smoothingTimeConstant=.35,this.analyser.minDecibels=-90,this.analyser.maxDecibels=-10,this.frequencyData=new Uint8Array(this.analyser.frequencyBinCount)),this.audioContext&&this.analyser&&(this.streamSource=this.audioContext.createMediaStreamSource(t),this.streamSource.connect(this.analyser),this.ownsStream=e?.owned??!1)}disconnectMediaStream(){this.streamSource&&(this.streamSource.disconnect(),this.streamSource=null),this.ownsStream=!1}isStreamConnected(){return this.streamSource!==null}async startMicrophoneListening(){try{let t=await navigator.mediaDevices.getUserMedia({audio:{echoCancellation:!0,noiseSuppression:!0,autoGainControl:!0}});await this.connectMediaStream(t,{owned:!0})}catch(t){throw rt.error("Failed to access microphone:",t),t}}stopMicrophoneListening(){this.ownsStream&&this.streamSource?.mediaStream&&this.streamSource.mediaStream.getTracks().forEach(t=>t.stop()),this.disconnectMediaStream()}enableHighpassFilter(t){t?.frequency&&(this.highpassDefaults.frequency=t.frequency),t?.q&&(this.highpassDefaults.q=t.q),(!this.analyser||!this.audioContext||!this.sourceNode)&&this.initialize(),this.ensureHighpassFilter(),this.highpassFilter&&(this.highpassFilter.frequency.value=this.highpassDefaults.frequency,this.highpassFilter.Q.value=this.highpassDefaults.q),this.isHighpassEnabled=!0,this.rebuildAudioGraph()}disableHighpassFilter(){this.isHighpassEnabled&&(this.isHighpassEnabled=!1,this.rebuildAudioGraph())}enableLowpassFilter(t){if(t?.frequency&&(this.lowpassDefaults.frequency=t.frequency),t?.q&&(this.lowpassDefaults.q=t.q),(!this.analyser||!this.audioContext||!this.sourceNode)&&this.initialize(),this.ensureLowpassFilters(),this.lowpassFilters.length>0){let e=this.lowpassDefaults.frequency,i=this.lowpassDefaults.q;this.lowpassFilters.forEach((n,s)=>{let r=Math.max(10,e*Math.pow(.6,s)),o=i+s*.35;n.frequency.value=r,n.Q.value=o})}this.isLowpassEnabled=!0,this.rebuildAudioGraph()}disableLowpassFilter(){this.isLowpassEnabled&&(this.isLowpassEnabled=!1,this.rebuildAudioGraph())}dispose(){this.pause(),this.stopMicrophoneListening();try{this.sourceNode?.disconnect()}catch{}try{this.analyser?.disconnect()}catch{}try{this.highpassFilter?.disconnect()}catch{}this.lowpassFilters.forEach(t=>{try{t.disconnect()}catch{}}),this.analyser=null,this.highpassFilter=null,this.lowpassFilters=[],this.sourceNode=null,this.isHighpassEnabled=!1,this.isLowpassEnabled=!1,this.audioContext&&(this.audioContext.close().catch(()=>{}),this.audioContext=null)}};var ru=class{canvas;config;scene;blobXyz=null;blackHole=null;particlesFace=null;eyeIris=null;jarvis=null;eleven=null;audio;currentState="idle";resizeObserver=null;tickHandle=null;lastTickTime=0;currentRenderer="blob-xyz";sceneControlsInitiallyEnabled=!1;constructor(t,e){this.canvas=t,this.config=e??{},this.audio=new Wg(e?.audio?.files??[]),this.scene=new Rf(t,e?.scene),this.sceneControlsInitiallyEnabled=this.scene.controls?.enabled??!1,this.initRenderer(),this.setupResizeHandling(),this.scene.onContextChange({onLost:()=>{this.stopTicking(),this.disposeActiveRenderer()},onRestored:()=>{this.initRenderer(),this.startTicking()}}),this.startTicking()}startTicking(){if(this.tickHandle!==null||typeof requestAnimationFrame>"u")return;this.lastTickTime=0;let t=Ri(),e=i=>{if(this.tickHandle=requestAnimationFrame(e),!t(i))return;let n=this.lastTickTime===0?0:Math.min((i-this.lastTickTime)/1e3,.05);this.lastTickTime=i,this.scene.update(n)};this.tickHandle=requestAnimationFrame(e)}stopTicking(){this.tickHandle!==null&&(cancelAnimationFrame(this.tickHandle),this.tickHandle=null)}disposeActiveRenderer(){this.blobXyz?.dispose(),this.blackHole?.dispose(),this.particlesFace?.dispose(),this.eyeIris?.dispose(),this.jarvis?.dispose(),this.eleven?.dispose(),this.blobXyz=null,this.blackHole=null,this.particlesFace=null,this.eyeIris=null,this.jarvis=null,this.eleven=null}initRenderer(){let t=this.config.renderer??"blob-xyz";t==="blob-xyz"?(this.currentRenderer="blob-xyz",this.initBlobXyzRenderer()):t==="black-hole"?(this.currentRenderer="black-hole",this.initBlackHoleRenderer()):t==="particles-face"?(this.currentRenderer="particles-face",this.initParticlesFaceRenderer()):t==="eye-iris"?(this.currentRenderer="eye-iris",this.initEyeIrisRenderer()):t==="jarvis"?(this.currentRenderer="jarvis",this.initJarvisRenderer()):t==="eleven"?(this.currentRenderer="eleven",this.initElevenRenderer()):(rt.warn(`Renderer type "${t}" not supported, falling back to blob-xyz`),this.currentRenderer="blob-xyz",this.initBlobXyzRenderer()),this.updateSceneControlsForRenderer()}updateSceneControlsForRenderer(){this.scene.controls&&(this.scene.controls.enabled=this.sceneControlsInitiallyEnabled&&!["eye-iris","jarvis","eleven"].includes(this.currentRenderer))}initBlobXyzRenderer(){let t=this.config.blob??{};if(this.blobXyz=new fm({scene:this.scene.scene,camera:this.scene.camera,renderer:this.scene.renderer,audio:this.audio,skin:t.skin,resolution:t.resolution,spikes:t.spikes,time:t.time,rotation:t.rotation,colors:t.colors,shininess:t.shininess,wireframe:t.wireframe,cursorFollow:t.cursorFollow,displacementWorker:t.displacementWorker}),this.scene.scene.add(this.blobXyz.getMesh()),t.position&&this.blobXyz.position.set(t.position.x,t.position.y),t.amplitude){let{x:e,y:i,z:n}=t.amplitude;this.blobXyz.setAmplitude(e,i,n)}if(t.touch){let{strength:e,duration:i,maxPoints:n}=t.touch;e!==void 0&&this.blobXyz.setTouchStrength(e),i!==void 0&&this.blobXyz.setTouchDuration(i),n!==void 0&&this.blobXyz.setMaxTouchPoints(n)}t.transition?.speed!==void 0&&this.blobXyz.setTransitionSpeed(t.transition.speed),this.applyInteractionConfig()}applyInteractionConfig(){let t=this.config.interaction;t?.click?.enabled??!0?this.blobXyz?.enableClickInteraction():this.blobXyz?.disableClickInteraction(),t?.hover?.cursorStyle&&(this.canvas.style.cursor=t.hover.cursorStyle);let e=t?.drag?.enabled;e!==void 0&&this.scene.controls&&(this.scene.controls.enabled=e)}initBlackHoleRenderer(){let t=this.config.blackHole??{};this.blackHole=new wm(this.scene.scene,this.scene.camera,this.scene.renderer,{colorScheme:t.colorScheme,core:t.core,disk:t.disk,colors:t.colors,stars:t.stars,animation:t.animation,effects:t.effects,audioEffects:t.audioEffects,scale:t.scale})}initParticlesFaceRenderer(){let t=this.config.particlesFace??{};this.particlesFace=new Pm({scene:this.scene.scene,camera:this.scene.camera,renderer:this.scene.renderer,audio:this.audio,...t})}initEyeIrisRenderer(){let t=this.config.eyeIris??{};this.eyeIris=new Lm(this.scene.scene,this.scene.camera,this.scene.renderer,{...t,audio:this.audio})}initJarvisRenderer(){this.jarvis=new Og(this.scene.scene,this.scene.camera,this.scene.renderer,{...this.config.jarvis??{},audio:this.audio}),this.jarvis.setState(this.currentState)}initElevenRenderer(){this.eleven=new su(this.scene.scene,this.scene.camera,this.scene.renderer,{...this.config.eleven??{},audio:this.audio}),this.eleven.setState(this.currentState)}setupResizeHandling(){this.resizeObserver=new ResizeObserver(t=>{for(let e of t){let{width:i,height:n}=e.contentRect;i>0&&n>0&&(this.scene.resize(i,n),this.currentRenderer==="blob-xyz"&&this.blobXyz?.position.refresh(),this.blackHole?.onResize(i,n),this.jarvis?.onResize(i,n))}}),this.resizeObserver.observe(this.canvas)}setState(t){if(this.currentState===t)return;let e=this.currentState;if(this.currentState=t,this.currentRenderer==="blob-xyz"&&this.blobXyz)switch(this.blobXyz.isListening=t==="listening",e==="thinking"&&t!=="thinking"&&this.blobXyz.stopThinking(),t){case"listening":break;case"thinking":this.blobXyz.startThinking()}this.currentRenderer==="black-hole"&&this.blackHole&&this.blackHole.setState(t),this.currentRenderer==="particles-face"&&this.particlesFace&&this.particlesFace.setState(t),this.currentRenderer==="eye-iris"&&this.eyeIris&&this.eyeIris.setState(t),this.currentRenderer==="jarvis"&&this.jarvis&&this.jarvis.setState(t),this.eleven?.setState(t),rt.debug(`Avatar state changed: ${e} \u2192 ${t}`)}getState(){return this.currentState}getRendererType(){return this.currentRenderer}switchRenderer(t){if(this.currentRenderer===t){rt.debug(`Already using ${t} renderer`);return}rt.info(`Switching renderer from ${this.currentRenderer} to ${t}`);let e=this.currentState;this.disposeActiveRenderer(),this.currentRenderer=t,t==="blob-xyz"?this.initBlobXyzRenderer():t==="black-hole"?this.initBlackHoleRenderer():t==="particles-face"?this.initParticlesFaceRenderer():t==="eye-iris"?this.initEyeIrisRenderer():t==="jarvis"?this.initJarvisRenderer():t==="eleven"&&this.initElevenRenderer(),this.updateSceneControlsForRenderer(),this.currentState="idle",this.setState(e),rt.info(`Renderer switched to ${t}`)}getBlob(){return this.blobXyz}getBlackHole(){return this.blackHole}getParticlesFace(){return this.particlesFace}getEyeIris(){return this.eyeIris}getJarvis(){return this.jarvis}getEleven(){return this.eleven}getAudio(){return this.audio}getScene(){return this.scene}setColors(t,e,i){this.blobXyz?.setColors(t,e,i)}setSkin(t){this.blobXyz?.setSkin(t)}setScale(t){this.blobXyz?.setScale(t)}setSpikes(t,e,i){this.blobXyz?.setSpikes(t,e,i)}setPosition(t,e){this.blobXyz?.position.set(t,e)}setRotation(t,e,i){this.blobXyz?.setRotation(t,e,i)}setShininess(t){this.blobXyz?.setShininess(t)}setWireframe(t){this.blobXyz?.setWireframe(t)}setOpacity(t){this.blobXyz?.setOpacity(t)}randomize(){if(this.currentRenderer==="blob-xyz")this.blobXyz?.setRandomBlob();else if(this.currentRenderer==="black-hole"){let t=["classic","fire","ice","nebula","void"],e=t[Math.floor(Math.random()*t.length)];this.blackHole?.setColorScheme(e)}else if(this.currentRenderer==="particles-face"){let t=Math.floor(Math.random()*360),e=`hsl(${t}, 80%, 75%)`,i=`hsl(${(t+60+Math.floor(Math.random()*120))%360}, 70%, 60%)`;this.particlesFace?.setColor(e),this.particlesFace?.setSecondaryColor(i)}else if(this.currentRenderer==="eye-iris"){let t=["light-brown","hazel","blue-grey","green-blue"],e=t[Math.floor(Math.random()*t.length)];this.eyeIris?.setPalettePreset(e),this.eyeIris?.setFiberDensity(Be.randFloat(90,160)),this.eyeIris?.setRadialStreakStrength(Be.randFloat(.4,1)),this.eyeIris?.setCollaretteStrength(Be.randFloat(.3,.9)),this.eyeIris?.setLimbalIntensity(Be.randFloat(.5,1))}else if(this.currentRenderer==="jarvis"){let t=["holo-cyan","neon-violet","arc-white","alert-amber"];this.jarvis?.setPalettePreset(t[Math.floor(Math.random()*t.length)])}else if(this.currentRenderer==="eleven"){let t=Object.keys(Pn);Math.random()<.5?this.eleven?.setPalettePreset(t[Math.floor(Math.random()*t.length)]??"eleven"):this.eleven?.setColors(nu())}}onConversationToggle(t){this.blobXyz&&(this.blobXyz.onConversationToggle=t)}onDoubleClick(t){this.blobXyz&&(this.blobXyz.onDoubleClick=t),this.jarvis&&(this.jarvis.onDoubleClick=t)}async connectMediaStream(t){await this.audio.connectMediaStream(t)}disconnectMediaStream(){this.audio.disconnectMediaStream()}exportGLTF(){this.currentRenderer==="blob-xyz"?this.blobXyz?.exportGLTF():this.currentRenderer==="black-hole"&&rt.warn("GLTF export not supported for black-hole renderer")}dispose(){this.stopTicking(),this.resizeObserver?.disconnect(),this.resizeObserver=null,this.disposeActiveRenderer(),this.audio.dispose(),this.scene.dispose()}};var ou=[{id:"rgb-pulse",name:"RGB Pulse",icon:"ph:lightning-duotone",blob:{skin:{type:"radial",colors:{x:"#ff0066",y:"#00ff66",z:"#6600ff"},opacity:1,shininess:80,lightIntensity:1.3,wireframe:!1,glassMode:!1,resolution:200},shape:{scale:3.2,position:{x:56,y:208,z:78},spikes:{x:.8,y:1.2,z:.6},amplitude:{x:1.5,y:.8,z:1.2}},animation:{time:{x:12,y:9,z:14},rotation:{x:.02,y:0,z:0},breathing:.02},cursorTouch:{hover:{enabled:!0,highlightOnHover:!0,cursorStyle:"pointer"},drag:{enabled:!0,sensitivity:1},touch:{strength:1.5,duration:800,maxPoints:8}}}},{id:"ocean-wave",name:"Ocean Wave",icon:"ph:waves-duotone",blob:{skin:{type:"banded",colors:{x:"#0077be",y:"#00d4ff",z:"#001a33"},opacity:.85,shininess:120,lightIntensity:1,wireframe:!1,glassMode:!1,resolution:220},shape:{scale:3.2,position:{x:22,y:260,z:260},spikes:{x:2.65,y:2.4,z:.35},amplitude:{x:.5,y:2,z:.6}},animation:{time:{x:5,y:3,z:4},rotation:{x:.01,y:.003,z:.002},breathing:.03},cursorTouch:{hover:{enabled:!0,highlightOnHover:!0,cursorStyle:"pointer"},drag:{enabled:!0,sensitivity:1},touch:{strength:.8,duration:1500,maxPoints:4}}}},{id:"sunset-glow",name:"Sunset",icon:"ph:sun-horizon-duotone",blob:{skin:{type:"radial",colors:{x:"#ff6b35",y:"#f7c59f",z:"#8b1e3f"},opacity:.33,shininess:200,lightIntensity:10.4,wireframe:!1,glassMode:!1,resolution:160},shape:{scale:3.2,position:{x:22,y:260,z:260},spikes:{x:8,y:8,z:8},amplitude:{x:1.1,y:.7,z:1}},animation:{time:{x:6,y:8,z:7},rotation:{x:.001,y:.002,z:.001},breathing:.015},cursorTouch:{hover:{enabled:!0,highlightOnHover:!0,cursorStyle:"pointer"},drag:{enabled:!0,sensitivity:1},touch:{strength:1.2,duration:1200,maxPoints:6}}}},{id:"aurora-borealis",name:"Aurora",icon:"ph:star-duotone",blob:{skin:{type:"radial",colors:{x:"#00ff87",y:"#60efff",z:"#7b2cbf"},opacity:.95,shininess:100,lightIntensity:3.5,wireframe:!1,glassMode:!1,resolution:240},shape:{scale:3.2,position:{x:306,y:40,z:300},spikes:{x:0,y:0,z:4.6},amplitude:{x:0,y:0,z:2}},animation:{time:{x:0,y:0,z:10},rotation:{x:0,y:0,z:.004},breathing:.04},cursorTouch:{hover:{enabled:!0,highlightOnHover:!0,cursorStyle:"pointer"},drag:{enabled:!0,sensitivity:1},touch:{strength:.6,duration:2e3,maxPoints:3}}}},{id:"lava-flow",name:"Lava",icon:"ph:fire-simple-duotone",blob:{skin:{type:"banded",colors:{x:"#ff4500",y:"#ff8c00",z:"#8b0000"},opacity:1,shininess:30,lightIntensity:1.8,wireframe:!1,glassMode:!1,resolution:150},shape:{scale:3.2,position:{x:22,y:260,z:260},spikes:{x:1.2,y:.9,z:1.4},amplitude:{x:1.3,y:1.1,z:1.5}},animation:{time:{x:10,y:12,z:8},rotation:{x:.002,y:.001,z:.003},breathing:.05},cursorTouch:{hover:{enabled:!0,highlightOnHover:!0,cursorStyle:"pointer"},drag:{enabled:!0,sensitivity:1.2},touch:{strength:2,duration:600,maxPoints:10}}}},{id:"cotton-candy",name:"Cotton Candy",icon:"ph:cloud-duotone",blob:{skin:{type:"banded",colors:{x:"#ffb6c1",y:"#87ceeb",z:"#dda0dd"},opacity:.15,shininess:176,lightIntensity:1.6,wireframe:!0,glassMode:!1,resolution:204},shape:{scale:3.2,position:{x:22,y:260,z:260},spikes:{x:1.2,y:1,z:.95},amplitude:{x:3.6,y:1.3,z:.9}},animation:{time:{x:7.3,y:.1,z:6.5},rotation:{x:.003,y:.002,z:.004},breathing:.025},cursorTouch:{hover:{enabled:!0,highlightOnHover:!0,cursorStyle:"pointer"},drag:{enabled:!0,sensitivity:.8},touch:{strength:.5,duration:1800,maxPoints:4}}}},{id:"midnight-void",name:"Midnight",icon:"ph:moon-duotone",blob:{skin:{type:"radial",colors:{x:"#1a1a2e",y:"#16213e",z:"#0f3460"},opacity:1,shininess:0,lightIntensity:200.5,wireframe:!1,glassMode:!1,resolution:260},shape:{scale:3.2,position:{x:22,y:260,z:260},spikes:{x:.4,y:1.6,z:.3},amplitude:{x:.8,y:.5,z:1}},animation:{time:{x:4,y:6,z:5},rotation:{x:.001,y:.0015,z:8e-4},breathing:.01},cursorTouch:{hover:{enabled:!0,highlightOnHover:!1,cursorStyle:"pointer"},drag:{enabled:!0,sensitivity:.5},touch:{strength:2.4,duration:2500,maxPoints:2}}}},{id:"toxic-slime",name:"Toxic",icon:"ph:skull-duotone",blob:{skin:{type:"striped",colors:{x:"#39ff14",y:"#16bb16",z:"#32cd32"},opacity:.7,shininess:60,lightIntensity:1.6,wireframe:!0,glassMode:!1,resolution:140},shape:{scale:3.2,position:{x:22,y:260,z:260},spikes:{x:1.8,y:1.2,z:2},amplitude:{x:1.5,y:1.3,z:1.7}},animation:{time:{x:11,y:14,z:9},rotation:{x:.005,y:.003,z:.006},breathing:.06},cursorTouch:{hover:{enabled:!0,highlightOnHover:!0,cursorStyle:"crosshair"},drag:{enabled:!0,sensitivity:1.5},touch:{strength:2.5,duration:500,maxPoints:12}}}},{id:"royal-gold",name:"Royal Gold",icon:"ph:crown-duotone",blob:{skin:{type:"banded",colors:{x:"#ffd700",y:"#daa520",z:"#b8860b"},opacity:1,shininess:200,lightIntensity:1.3,wireframe:!1,glassMode:!1,resolution:200},shape:{scale:3.2,position:{x:17,y:277,z:18},spikes:{x:2.2,y:.35,z:.2},amplitude:{x:.6,y:.7,z:2.5}},animation:{time:{x:3,y:5,z:4},rotation:{x:0,y:0,z:2e-4},breathing:.015},cursorTouch:{hover:{enabled:!0,highlightOnHover:!0,cursorStyle:"pointer"},drag:{enabled:!0,sensitivity:.7},touch:{strength:.7,duration:1400,maxPoints:5}}}},{id:"ice-crystal",name:"Ice",icon:"ph:snowflake-duotone",blob:{skin:{type:"radial",colors:{x:"#e0ffff",y:"#add8e6",z:"#87ceeb"},opacity:1,shininess:180,lightIntensity:1.7,wireframe:!1,glassMode:!0,resolution:280},shape:{scale:3.2,position:{x:70,y:305,z:294},spikes:{x:1,y:1.8,z:.2},amplitude:{x:.4,y:2,z:.5}},animation:{time:{x:0,y:0,z:1},rotation:{x:.001,y:.001,z:.001},breathing:.008},cursorTouch:{hover:{enabled:!0,highlightOnHover:!0,cursorStyle:"pointer"},drag:{enabled:!0,sensitivity:.5},touch:{strength:.3,duration:3e3,maxPoints:2}}}},{id:"forest-moss",name:"Forest",icon:"ph:tree-duotone",blob:{skin:{type:"banded",colors:{x:"#228b22",y:"#006400",z:"#8fbc8f"},opacity:1,shininess:40,lightIntensity:10,wireframe:!1,glassMode:!1,resolution:170},shape:{scale:3.2,position:{x:22,y:260,z:260},spikes:{x:0,y:5,z:1.6},amplitude:{x:0,y:2,z:3}},animation:{time:{x:5,y:5,z:5},rotation:{x:0,y:.001,z:0},breathing:.02},cursorTouch:{hover:{enabled:!0,highlightOnHover:!0,cursorStyle:"pointer"},drag:{enabled:!0,sensitivity:1},touch:{strength:1,duration:1100,maxPoints:5}}}},{id:"planet-swirl",name:"Planet",icon:"ph:planet-duotone",blob:{skin:{type:"radial",colors:{x:"#663399",y:"#ff1493",z:"#00ced1"},opacity:.9,shininess:100,lightIntensity:1.2,wireframe:!1,glassMode:!1,resolution:210},shape:{scale:3.2,position:{x:0,y:0,z:0},spikes:{x:.1,y:.1,z:.1},amplitude:{x:1.4,y:1.9,z:.2}},animation:{time:{x:13,y:5,z:10},rotation:{x:.003,y:.005,z:.002},breathing:.025},cursorTouch:{hover:{enabled:!0,highlightOnHover:!0,cursorStyle:"pointer"},drag:{enabled:!0,sensitivity:1},touch:{strength:1.3,duration:900,maxPoints:7}}}}],au=[{id:"black-hole-classic",name:"Classic",icon:"ph:circle-duotone",blackHole:{colorScheme:{preset:"classic"},colors:{hot:"#ffffff",mid1:"#ff7733",mid2:"#ff4477",mid3:"#7744ff",outer:"#4477ff"},core:{radius:1.3,blackHoleRadius:1.3,eventHorizonRadius:1.365,glowIntensity:1,pulseSpeed:2.5},disk:{innerRadius:.2,outerRadius:8,tiltAngle:Math.PI/3,flowSpeed:.22,noiseScale:2.5,density:1.3},effects:{bloomIntensity:.8,bloomThreshold:.8,bloomRadius:.7,lensingStrength:.12,lensingRadius:.3,chromaticAberration:.005},animation:{autoRotate:!1,autoRotateSpeed:.1,diskRotationSpeed:.005,starsRotationSpeed:.003}}},{id:"black-hole-inferno",name:"Inferno",icon:"ph:fire-duotone",blackHole:{colorScheme:{preset:"fire"},colors:{hot:"#ffffff",mid1:"#ffcc00",mid2:"#ff6600",mid3:"#ff3300",outer:"#990000"},core:{radius:1.3,blackHoleRadius:1.3,eventHorizonRadius:1.365,glowIntensity:1.3,pulseSpeed:3},disk:{innerRadius:.15,outerRadius:9,tiltAngle:Math.PI/2.5,flowSpeed:.3,noiseScale:3,density:1.5},effects:{bloomIntensity:1,bloomThreshold:.7,bloomRadius:.8,lensingStrength:.14,lensingRadius:.35,chromaticAberration:.008},animation:{autoRotate:!1,autoRotateSpeed:.1,diskRotationSpeed:.008,starsRotationSpeed:.002}}},{id:"black-hole-frozen",name:"Frozen",icon:"ph:snowflake-duotone",blackHole:{colorScheme:{preset:"ice"},colors:{hot:"#ffffff",mid1:"#aaffff",mid2:"#66ccff",mid3:"#3399ff",outer:"#0066cc"},core:{radius:1.3,blackHoleRadius:1.3,eventHorizonRadius:1.365,glowIntensity:.8,pulseSpeed:1.8},disk:{innerRadius:.25,outerRadius:7,tiltAngle:Math.PI/4,flowSpeed:.15,noiseScale:2,density:1.1},effects:{bloomIntensity:.9,bloomThreshold:.85,bloomRadius:.6,lensingStrength:.1,lensingRadius:.28,chromaticAberration:.006},animation:{autoRotate:!1,autoRotateSpeed:.08,diskRotationSpeed:.003,starsRotationSpeed:.004}}},{id:"black-hole-nebula",name:"Nebula",icon:"ph:planet-duotone",blackHole:{colorScheme:{preset:"nebula"},colors:{hot:"#ffccff",mid1:"#ff66ff",mid2:"#cc33ff",mid3:"#6633cc",outer:"#330066"},core:{radius:1.4,blackHoleRadius:1.4,eventHorizonRadius:1.47,glowIntensity:1.1,pulseSpeed:2.2},disk:{innerRadius:.2,outerRadius:10,tiltAngle:Math.PI/3.5,flowSpeed:.18,noiseScale:3.5,density:1.4},effects:{bloomIntensity:1,bloomThreshold:.75,bloomRadius:.9,lensingStrength:.15,lensingRadius:.32,chromaticAberration:.01},animation:{autoRotate:!1,autoRotateSpeed:.12,diskRotationSpeed:.004,starsRotationSpeed:.003}}},{id:"black-hole-void",name:"Void",icon:"ph:moon-duotone",blackHole:{colorScheme:{preset:"void"},colors:{hot:"#666666",mid1:"#444444",mid2:"#333333",mid3:"#222222",outer:"#111111"},core:{radius:1.5,blackHoleRadius:1.5,eventHorizonRadius:1.575,glowIntensity:.5,pulseSpeed:1.5},disk:{innerRadius:.3,outerRadius:6,tiltAngle:Math.PI/2.8,flowSpeed:.1,noiseScale:1.8,density:.8},effects:{bloomIntensity:.4,bloomThreshold:.9,bloomRadius:.5,lensingStrength:.18,lensingRadius:.4,chromaticAberration:.003},animation:{autoRotate:!1,autoRotateSpeed:.05,diskRotationSpeed:.002,starsRotationSpeed:.001}}},{id:"black-hole-interstellar",name:"Interstellar",icon:"ph:star-duotone",blackHole:{colorScheme:{preset:"classic"},colors:{hot:"#ffffff",mid1:"#ffdd88",mid2:"#ffaa44",mid3:"#ff6622",outer:"#cc3300"},core:{radius:1.2,blackHoleRadius:1.2,eventHorizonRadius:1.26,glowIntensity:.9,pulseSpeed:2},disk:{innerRadius:.18,outerRadius:12,tiltAngle:Math.PI/2,flowSpeed:.25,noiseScale:2.8,density:1.2},effects:{bloomIntensity:.85,bloomThreshold:.82,bloomRadius:.75,lensingStrength:.16,lensingRadius:.38,chromaticAberration:.007},animation:{autoRotate:!0,autoRotateSpeed:.08,diskRotationSpeed:.006,starsRotationSpeed:.002}}},{id:"black-hole-quasar",name:"Quasar",icon:"ph:sun-duotone",blackHole:{colorScheme:{preset:"classic"},colors:{hot:"#ffffff",mid1:"#88ffff",mid2:"#44aaff",mid3:"#2266ff",outer:"#0033cc"},core:{radius:1.1,blackHoleRadius:1.1,eventHorizonRadius:1.155,glowIntensity:1.5,pulseSpeed:3.5},disk:{innerRadius:.12,outerRadius:15,tiltAngle:Math.PI/6,flowSpeed:.35,noiseScale:4,density:1.8},effects:{bloomIntensity:1.2,bloomThreshold:.65,bloomRadius:1,lensingStrength:.08,lensingRadius:.25,chromaticAberration:.012},animation:{autoRotate:!1,autoRotateSpeed:.15,diskRotationSpeed:.01,starsRotationSpeed:.004}}},{id:"black-hole-aurora",name:"Aurora",icon:"ph:rainbow-duotone",blackHole:{colorScheme:{preset:"classic"},colors:{hot:"#aaffaa",mid1:"#44ff88",mid2:"#00ffcc",mid3:"#00aaff",outer:"#4488ff"},core:{radius:1.3,blackHoleRadius:1.3,eventHorizonRadius:1.365,glowIntensity:1,pulseSpeed:2.8},disk:{innerRadius:.22,outerRadius:8.5,tiltAngle:Math.PI/3.2,flowSpeed:.2,noiseScale:2.2,density:1.3},effects:{bloomIntensity:.9,bloomThreshold:.78,bloomRadius:.72,lensingStrength:.11,lensingRadius:.3,chromaticAberration:.006},animation:{autoRotate:!1,autoRotateSpeed:.1,diskRotationSpeed:.005,starsRotationSpeed:.003}}}],lu=[{id:"eye-iris-light-brown",name:"Light Brown",icon:"ph:eye-duotone",eyeIris:{palettePreset:"light-brown",geometry:{irisRadius:.92,pupilRadius:.24,limbalRingWidth:.07},detail:{fiberDensity:162,fiberSharpness:.62,radialStreakStrength:.92,collaretteStrength:.74,limbalIntensity:1,noiseStrength:.24,cryptStrength:.94,furrowStrength:.78,ringContrast:.88,sectorMix:.52,pigmentMottleStrength:.64,spokesStrength:.56,innerRingStrength:.7},color:{base:"#8f4b24",secondary:"#b06a34",accent:"#e2a24d",limbal:"#3b1d10",collarette:"#a35a2c",crypt:"#2a160d",streak:"#f0b265"},animation:{shimmerSpeed:.14,shimmerStrength:.08,patternFlow:.22,patternRotation:.06},scale:5}},{id:"eye-iris-hazel",name:"Hazel",icon:"ph:eye-duotone",eyeIris:{palettePreset:"hazel",geometry:{irisRadius:.94,pupilRadius:.22,limbalRingWidth:.06},detail:{fiberDensity:170,fiberSharpness:.66,radialStreakStrength:.98,collaretteStrength:.74,limbalIntensity:1.02,noiseStrength:.28,cryptStrength:.92,furrowStrength:.74,ringContrast:.86,sectorMix:.58,pigmentMottleStrength:.7,spokesStrength:.6,innerRingStrength:.72},color:{base:"#6b4b23",secondary:"#a37229",accent:"#d0a73c",limbal:"#2b190a",collarette:"#845223",crypt:"#1d1208",streak:"#d6b45b"},animation:{shimmerSpeed:.16,shimmerStrength:.1,patternFlow:.24,patternRotation:.08},scale:5}},{id:"eye-iris-blue-grey",name:"Blue Grey",icon:"ph:eye-duotone",eyeIris:{palettePreset:"blue-grey",geometry:{irisRadius:.94,pupilRadius:.21,limbalRingWidth:.07},detail:{fiberDensity:182,fiberSharpness:.74,radialStreakStrength:1.04,collaretteStrength:.62,limbalIntensity:1.08,noiseStrength:.2,cryptStrength:1,furrowStrength:.8,ringContrast:.92,sectorMix:.44,pigmentMottleStrength:.54,spokesStrength:.64,innerRingStrength:.62},color:{base:"#73879b",secondary:"#9db2c4",accent:"#d6e3ef",limbal:"#2b3540",collarette:"#8398ab",crypt:"#1d2530",streak:"#dce7f0"},animation:{shimmerSpeed:.12,shimmerStrength:.08,patternFlow:.18,patternRotation:.05},scale:5}},{id:"eye-iris-green-blue",name:"Green Blue",icon:"ph:eye-duotone",eyeIris:{palettePreset:"green-blue",geometry:{irisRadius:.94,pupilRadius:.2,limbalRingWidth:.065},detail:{fiberDensity:190,fiberSharpness:.68,radialStreakStrength:1.06,collaretteStrength:.68,limbalIntensity:1.04,noiseStrength:.24,cryptStrength:.96,furrowStrength:.82,ringContrast:.9,sectorMix:.66,pigmentMottleStrength:.74,spokesStrength:.6,innerRingStrength:.68},color:{base:"#2f8f84",secondary:"#4ac1aa",accent:"#a1e75c",limbal:"#12483e",collarette:"#3ea892",crypt:"#0d3129",streak:"#9fe5b2"},animation:{shimmerSpeed:.14,shimmerStrength:.09,patternFlow:.22,patternRotation:.07},scale:5}}];var PM={skin:"radial",colors:{x:"#ff0066",y:"#00ff66",z:"#6600ff"},scale:3.2,spikes:{x:3.1,y:3.6,z:2.8},amplitude:{x:.95,y:1,z:.88},time:{x:1,y:1,z:1},rotation:{x:.002,y:.003,z:.001},orientation:{x:0,y:0,z:0},breathing:.035,shininess:50,lightIntensity:0,opacity:1,wireframe:!1,resolution:180},IM={skin:"banded",scale:3.2,spikes:{x:1.2,y:1,z:.95},amplitude:{x:3.6,y:1.3,z:.9},time:{x:7.3,y:.1,z:6.5},rotation:{x:.003,y:.002,z:.004},orientation:{x:22,y:260,z:260},breathing:.025,shininess:176,lightIntensity:1.6,opacity:.15,wireframe:!0,resolution:200},it=(t,e,i,n={})=>({...IM,colors:{x:t,y:e,z:i},...n}),ti={opacity:1,wireframe:!1},ls=t=>({spikes:{x:t,y:t*.9,z:t*1.1},amplitude:{x:1.8,y:1.8,z:1.8},time:{x:3,y:2,z:3}}),Xg={kwami:PM,"cotton-candy":it("#ffb6c1","#87ceeb","#dda0dd"),aurora:it("#7cf5c8","#5b8cff","#c58bff"),ember:it("#ffb36b","#ff5e7e","#ffd86b"),glacier:it("#bfe9ff","#7fb2ff","#e6f7ff"),matcha:it("#b8e986","#6fcf97","#f2f7a1"),lavender:it("#c3b1e1","#9f86c0","#f1d1f5"),midnight:it("#6366f1","#0ea5e9","#a855f7"),opal:it("#ffb6c1","#87ceeb","#dda0dd",{skin:"iridescent",...ti}),"soap-bubble":it("#ffb6c1","#87ceeb","#dda0dd",{skin:"iridescent"}),chromatic:it("#00f5d4","#9b5de5","#f15bb5",{skin:"spiral"}),chrome:it("#eef2ff","#6b7280","#ffffff",{skin:"chrome",...ti}),"liquid-gold":it("#ffd27a","#a16207","#fff4d6",{skin:"chrome",...ti}),cobalt:it("#a5b4fc","#1e1b4b","#e0e7ff",{skin:"metallic",...ti}),"neon-plasma":it("#ff3cac","#784ba0","#2b86c5",{skin:"plasma"}),hologram:it("#7df9ff","#b388ff","#ff80ab",{skin:"hologram"}),gummy:it("#3ddc97","#0b6e4f","#c7f9cc",{skin:"jade",...ti}),"pop-art":it("#00bbf9","#f15bb5","#fee440",{skin:"halftone"}),zebra:it("#f8fafc","#0f172a","#94a3b8",{skin:"striped",...ti}),marble:it("#f5f5f4","#57534e","#d6b98c",{skin:"marble",...ti}),terracotta:it("#e2725b","#8c3b2a","#f4c7a1",{skin:"clay",...ti}),wax:it("#ffcf99","#ff7a59","#fff1d6",{skin:"subsurface",...ti}),cartoon:it("#ff6b6b","#4d96ff","#ffd93d",{skin:"toon-matcap",...ti}),"comic-ink":it("#fef08a","#111827","#f97316",{skin:"outlined",...ti}),terraces:it("#2dd4bf","#155e75","#fde68a",{skin:"stepped",...ti}),ghost:it("#e0f2fe","#38bdf8","#ffffff",{skin:"fresnel"}),thistle:it("#d8b4fe","#7e22ce","#f0abfc",ls(5)),static:it("#7df9ff","#b388ff","#ff80ab",{skin:"hologram",...ls(7)}),magma:it("#ff4d00","#7f1d1d","#ffd166",{skin:"plasma",...ls(4)}),"sea-urchin":it("#6d28d9","#1e1b4b","#c4b5fd",{skin:"metallic",...ti,...ls(7)}),cactus:it("#4ade80","#14532d","#d9f99d",{skin:"jade",...ti,...ls(6)}),durian:it("#d9e021","#6b7a0f","#f7f3a1",{skin:"clay",...ti,...ls(6.5)}),"morning-star":it("#e5e7eb","#374151","#ffffff",{skin:"chrome",...ti,...ls(6)}),pufferfish:it("#fde047","#fb923c","#fef9c3",{skin:"toon-matcap",...ti,...ls(5)})},qg={tinta:{primary:"#fcd05b",secondary:"#8a6a1c",accent:"#fff6dc"},aurora:{primary:"#22d3ee",secondary:"#7c5cd6",accent:"#e6fffb"},oceano:{primary:"#38bdf8",secondary:"#1d4ed8",accent:"#e0f6ff"},atardecer:{primary:"#fb923c",secondary:"#be185d",accent:"#fff1e0"},esmeralda:{primary:"#34d399",secondary:"#3f7d14",accent:"#e8fff4"},violeta:{primary:"#a78bfa",secondary:"#a21caf",accent:"#f3edff"},fuego:{primary:"#f87171",secondary:"#b45309",accent:"#ffe9e0"},rosa:{primary:"#f472b6",secondary:"#9d4edd",accent:"#ffe8f4"},oro:{primary:"#fbbf24",secondary:"#92400e",accent:"#fff8db"},grafito:{primary:"#cbd5e1",secondary:"#475569",accent:"#ffffff"}},Yg={eleven:["#cadcfc","#a0b9d1"],sand:["#f6e7d8","#e0cfc2"],silver:["#e5e7eb","#9ca3af"],ocean:["#1e6fd9","#7cc4ff"],sunset:["#f97316","#fcd34d"],mint:["#10b981","#a7f3d0"],violet:["#7c3aed","#c4b5fd"],rose:["#e11d48","#fda4af"]};var xt=(t,e,i,n,s,r,o,a={})=>({key:t,label:e,kind:"range",min:i,max:n,step:s,value:r,set:o,...a}),Qi=(t,e,i,n,s={})=>({key:t,label:e,kind:"toggle",value:i,set:n,...s}),Er=(t,e,i,n,s,r)=>({key:t,label:e,kind:"choice",options:i,value:n,set:s,derive:r}),Tt=(t,e,i,n)=>({key:t,label:e,kind:"color",value:i,set:n}),DM=(t,e,i,n,s)=>({key:t,label:e,kind:"text",value:i,max:n,set:s}),Tr=(t,e,i,n,s,[r,o,a],l)=>["X","Y","Z"].map((c,h)=>xt(t+c,`${e} ${c}`,i,n,s,[r,o,a][h],l,{link:t})),Gl=(t,e=i=>i)=>t.map(i=>[i,e(i)]),Dn=t=>t.replace(/-/g," ").replace(/^./,e=>e.toUpperCase()),cs=Math.PI/180,LM={core:["radial","banded","striped","marble","fresnel","iridescent","spiral","plasma","gradient"],material:["matte","glossy","metallic","subsurface","chrome","clay","jade"],stylized:["toon-matcap","hologram","flat","stepped","halftone","outlined"]},UM=Object.entries(LM).flatMap(([t,e])=>e.map(i=>[i,`${Dn(i)} \xB7 ${t}`])),NM=(t,e)=>t.setSpikes(e.spikesX,e.spikesY,e.spikesZ),kM=(t,e)=>t.setAmplitude(e.amplitudeX,e.amplitudeY,e.amplitudeZ),FM=(t,e)=>t.setTime(e.timeX,e.timeY,e.timeZ),zM=(t,e)=>t.setRotation(e.rotationX,e.rotationY,e.rotationZ),OM=(t,e)=>t.getMesh().rotation.set(e.orientationX*cs,e.orientationY*cs,e.orientationZ*cs),Bl=(t,e)=>t.setColors(e.colorX,e.colorY,e.colorZ),Ji=t=>(e,i)=>{e.audioEffects[t]=i[t]},BM={name:"Kwami",renderer:"blob-xyz",get:t=>t.getBlob(),avatar:[{title:"Skin",fields:[Er("skin","Skin",UM,"radial",(t,e)=>{t.setSkin(e.skin),Bl(t,e),t.setOpacity(e.opacity),t.setShininess(e.shininess),t.setLightIntensity(e.lightIntensity),t.setWireframe(e.wireframe)})]},{title:"Colours",palettes:!0,fields:[Tt("colorX","Colour X","#ff0066",Bl),Tt("colorY","Colour Y","#00ff66",Bl),Tt("colorZ","Colour Z","#6600ff",Bl)]},{title:"Material",fields:[xt("opacity","Opacity",.05,1,.01,1,(t,e)=>t.setOpacity(e.opacity),{random:!1}),xt("shininess","Shininess",1,200,1,50,(t,e)=>t.setShininess(e.shininess)),xt("lightIntensity","Light",0,7.5,.1,0,(t,e)=>t.setLightIntensity(e.lightIntensity)),xt("resolution","Detail",32,512,8,180,(t,e)=>t.setResolution(e.resolution),{random:!1}),Qi("wireframe","Wireframe",!1,(t,e)=>t.setWireframe(e.wireframe)),Qi("glass","Glass",!1,(t,e)=>t.setGlassMode(e.glass))]},{title:"Size",fields:[xt("scale","Scale",.5,5,.1,3.2,()=>{},{random:!1})]},{title:"Orientation",fields:Tr("orientation","Turn",0,360,1,[0,0,0],OM)},{title:"Spikes",fields:Tr("spikes","Spikes",0,8,.05,[3.1,3.6,2.8],NM)},{title:"Wave amplitude",fields:Tr("amplitude","Amplitude",0,4,.05,[.95,1,.88],kM)},{title:"Animation speed",fields:Tr("time","Speed",0,15,.1,[1,1,1],FM)},{title:"Auto rotation",fields:Tr("rotation","Rotation",0,.02,.001,[.002,.003,.001],zM)},{title:"Idle breathing",fields:[xt("breathing","Breathing",0,.2,.005,.035,Ji("breathing"))]}],audio:[{title:"Voice reaction",fields:[Qi("enabled","React to the voice",!0,Ji("enabled"),{random:!1}),xt("reactivity","Intensity",.1,4,.05,1.45,Ji("reactivity")),xt("spikeDensity","Spike density",0,4,.05,1.18,Ji("spikeDensity")),xt("sensitivity","Threshold",.01,.2,.005,.075,Ji("sensitivity")),xt("responseSpeed","Response speed",0,1,.05,.65,Ji("responseSpeed")),xt("transientBoost","Punch",0,1,.05,.24,Ji("transientBoost")),Qi("rotateWhilePlaying","Turn while speaking",!0,Ji("rotateWhilePlaying"))]},{title:"Frequency bands",fields:[xt("bassSpike","Bass",0,2,.05,.55,Ji("bassSpike")),xt("midSpike","Mid",0,2,.05,.58,Ji("midSpike")),xt("highSpike","High",0,2,.05,.35,Ji("highSpike"))]}]},HM={name:"Eleven orb",renderer:"eleven",get:t=>t.getEleven(),avatar:[{title:"Colours",palettes:!0,fields:[Er("palette","Palette",Gl(Object.keys(Pn),Dn),"eleven",null,t=>{let[e,i]=Pn[t.palette];return{darker:e,lighter:i}}),Tt("darker","Darker","#cadcfc",(t,e)=>t.setColors([e.darker,e.lighter])),Tt("lighter","Lighter","#a0b9d1",(t,e)=>t.setColors([e.darker,e.lighter]))]},{title:"Size",fields:[xt("fill","Size",.2,1,.01,.66,(t,e)=>t.setFill(e.fill))]}],audio:[]},Hl=(t,e)=>t.setColors({primary:e.primary,secondary:e.secondary,accent:e.accent,alert:e.alert}),VM={name:"Jarvis",renderer:"jarvis",get:t=>t.getJarvis(),avatar:[{title:"Colours",palettes:!0,fields:[Er("palette","Palette",Gl(Object.keys(Sr),Dn),"holo-cyan",null,t=>{let{primary:e,secondary:i,accent:n,alert:s}=Sr[t.palette];return{primary:e,secondary:i,accent:n,alert:s}}),Tt("primary","Lines","#3ef2ff",Hl),Tt("secondary","Structure","#127f8c",Hl),Tt("accent","Highlights","#e8ffff",Hl),Tt("alert","Alert","#ff3d6e",Hl)]},{title:"Behaviour",fields:[xt("intensity","Intensity",.3,2,.01,1,(t,e)=>t.setIntensity(e.intensity)),xt("rotationSpeed","Rotation speed",0,3,.05,1,(t,e)=>t.setRotationSpeed(e.rotationSpeed)),xt("parallax","Pointer parallax",0,1.5,.05,1,(t,e)=>t.setParallax(e.parallax)),xt("depth","3D depth",0,2,.05,1,(t,e)=>t.setDepth(e.depth)),xt("scale","Scale",.5,1.6,.01,1,(t,e)=>t.setScale(e.scale),{random:!1})]},{title:"Interface",fields:[DM("title","Title","KWAMI",24,(t,e)=>t.setTitle(e.title)),Er("quality","Quality",[["auto","By size"],["low","Low"],["medium","Medium"],["high","High"]],"auto",null),Qi("labels","Labels",!0,null),Qi("panels","Panels",!0,null),Qi("grid","Grid",!0,null),Qi("backdrop","Backdrop",!1,(t,e)=>t.setBackdrop(e.backdrop))]}],audio:[{title:"Voice reaction",fields:[xt("reactivity","Reactivity",0,2.5,.05,1,(t,e)=>t.setReactivity(e.reactivity))]}]},Ao=(t,e)=>t.setColors({hot:e.hot,mid1:e.mid1,mid2:e.mid2,mid3:e.mid3,outer:e.outer}),hs=t=>e=>(i,n)=>i[t](n[e]),It=(t,e,i,n,s,r,o,a)=>xt(t,e,i,n,s,r,hs(o)(t),a),GM={name:"Black hole",renderer:"black-hole",get:t=>t.getBlackHole(),avatar:[{title:"Colours",fields:[Er("colorScheme","Scheme",Gl(["classic","fire","ice","nebula","void"],Dn),"classic",null,(t,e)=>(e.setColorScheme(t.colorScheme),e.getColors())),Tt("hot","Hot","#ffffff",Ao),Tt("mid1","Mid 1","#ff7733",Ao),Tt("mid2","Mid 2","#ff4477",Ao),Tt("mid3","Mid 3","#7744ff",Ao),Tt("outer","Outer","#4477ff",Ao)]},{title:"Size",fields:[It("scale","Scale",.3,2,.05,1,"setScale",{random:!1}),It("cameraZoom","Camera zoom",.5,3,.05,.7,"setCameraZoom",{random:!1})]},{title:"Core",fields:[It("blackHoleRadius","Black hole radius",.5,3,.05,1.3,"setBlackHoleRadius"),It("eventHorizonRadius","Event horizon",.5,4,.05,1.365,"setEventHorizonRadius"),It("glowIntensity","Glow",0,3,.05,1,"setGlowIntensity"),It("pulseSpeed","Pulse speed",0,6,.1,2.5,"setPulseSpeed")]},{title:"Accretion disk",fields:[It("diskInnerRadius","Inner gap",0,2,.05,.2,"setDiskInnerRadius"),It("diskOuterRadius","Outer radius",3,15,.1,8,"setDiskOuterRadius"),It("diskFlowSpeed","Flow",0,1,.01,.22,"setDiskFlowSpeed"),It("diskNoiseScale","Noise scale",.5,6,.1,2.5,"setDiskNoiseScale"),It("diskDensity","Density",.2,3,.05,1.3,"setDiskDensity"),xt("diskTilt","Tilt",0,90,1,60,(t,e)=>t.setDiskTiltAngle(e.diskTilt*cs),{unit:"\xB0"})]},{title:"Effects",fields:[It("bloomIntensity","Bloom",0,3,.05,.8,"setBloomIntensity"),It("bloomThreshold","Bloom threshold",0,1,.05,.8,"setBloomThreshold"),It("bloomRadius","Bloom radius",0,1.5,.05,.7,"setBloomRadius"),It("lensingStrength","Lensing",0,.5,.01,.12,"setLensingStrength"),It("lensingRadius","Lensing radius",0,1,.02,.3,"setLensingRadius"),It("chromaticAberration","Chromatic aberration",0,.03,.001,.005,"setChromaticAberration")]},{title:"Motion",fields:[Qi("autoRotate","Turn by itself",!1,hs("setAutoRotate")("autoRotate")),It("diskRotationSpeed","Disk rotation",0,.05,.001,.005,"setDiskRotationSpeed"),It("starsRotationSpeed","Stars rotation",0,.02,5e-4,.003,"setStarsRotationSpeed"),It("twinkleSpeed","Twinkle",0,6,.1,2.5,"setTwinkleSpeed")]},{title:"Orientation",fields:Tr("orientation","Turn",0,360,1,[0,0,0],(t,e)=>t.setOrientation(e.orientationX*cs,e.orientationY*cs,e.orientationZ*cs))}],audio:[{title:"Voice reaction",fields:[Qi("audioEnabled","React to the voice",!0,hs("setAudioEnabled")("audioEnabled"),{random:!1}),It("audioReactivity","Reactivity",0,3,.05,1,"setAudioReactivity")]}]},Ps=(t,e)=>t.setColors({base:e.base,secondary:e.secondary,accent:e.accent,limbal:e.limbal,collarette:e.collarette,crypt:e.crypt,streak:e.streak}),St=(t,e,i,n,s,r,o,a)=>xt(t,e,i,n,s,r,hs(o)(t),a),WM={name:"Eye",renderer:"eye-iris",get:t=>t.getEyeIris(),avatar:[{title:"Colours",fields:[Er("palettePreset","Palette",Gl(["light-brown","hazel","blue-grey","green-blue"],Dn),"hazel",null,(t,e)=>{e.setPalettePreset(t.palettePreset);let{base:i,secondary:n,accent:s,limbal:r,collarette:o,crypt:a,streak:l}=e.getConfig().color;return{base:i,secondary:n,accent:s,limbal:r,collarette:o,crypt:a,streak:l}}),Tt("base","Base","#6b4b23",Ps),Tt("secondary","Secondary","#a37229",Ps),Tt("accent","Accent","#d0a73c",Ps),Tt("limbal","Limbal ring","#2b190a",Ps),Tt("collarette","Collarette","#845223",Ps),Tt("crypt","Crypts","#1d1208",Ps),Tt("streak","Streaks","#d6b45b",Ps)]},{title:"Geometry",fields:[St("irisRadius","Iris",.5,1.2,.01,.94,"setIrisRadius"),St("pupilRadius","Pupil",.08,.5,.01,.22,"setPupilRadius"),St("limbalRingWidth","Limbal ring",0,.2,.01,.06,"setLimbalRingWidth"),St("scale","Scale",1.5,8,.05,4.2,"setScale",{random:!1})]},{title:"Fibers",fields:[St("fiberDensity","Density",40,1e3,1,168,"setFiberDensity"),St("fiberSharpness","Sharpness",0,3,.01,1,"setFiberSharpness"),St("radialStreakStrength","Radial streaks",0,2,.01,.98,"setRadialStreakStrength"),St("noiseStrength","Noise",0,3,.01,.28,"setNoiseStrength")]},{title:"Structures",fields:[St("collaretteStrength","Collarette",0,2,.01,.72,"setCollaretteStrength"),St("cryptStrength","Crypts",0,2,.01,.9,"setCryptStrength"),St("furrowStrength","Furrows",0,2,.01,.72,"setFurrowStrength"),St("innerRingStrength","Inner ring",0,2,.01,.92,"setInnerRingStrength"),St("limbalIntensity","Limbal intensity",0,2,.01,1.02,"setLimbalIntensity"),St("ringContrast","Ring contrast",0,2,.01,.82,"setRingContrast")]},{title:"Pigment",fields:[St("sectorMix","Sector mix",0,1,.01,.56,"setSectorMix"),St("pigmentMottleStrength","Mottle",0,2,.01,.95,"setPigmentMottleStrength"),St("spokesStrength","Spokes",0,2,.01,.9,"setSpokesStrength")]},{title:"Pattern motion",fields:[St("shimmerSpeed","Shimmer speed",0,1,.01,.16,"setShimmerSpeed"),St("shimmerStrength","Shimmer",0,.7,.01,.1,"setShimmerStrength"),St("patternFlow","Flow",0,1,.01,.24,"setPatternFlow"),St("patternRotation","Rotation",-.2,.5,.01,.08,"setPatternRotation")]}],audio:[{title:"Voice reaction",fields:[Qi("audioEnabled","React to the voice",!0,hs("setAudioEnabled")("audioEnabled"),{random:!1}),St("audioReactivity","Reactivity",0,3,.05,1,"setAudioReactivity"),St("pupilResponse","Pupil response",0,1,.01,.22,"setPupilResponse"),St("shimmerResponse","Shimmer response",0,1,.01,.35,"setShimmerResponse"),St("audioSmoothing","Smoothing",.6,.99,.01,.82,"setAudioSmoothing")]}]},Si=(t,e,i,n,s,r,o,a)=>xt(t,e,i,n,s,r,hs(o)(t),a),XM={name:"Particle face",renderer:"particles-face",get:t=>t.getParticlesFace(),avatar:[{title:"Colours",fields:[Tt("color","Primary","#aaccff",hs("setColor")("color")),Tt("secondaryColor","Secondary","#7744dd",hs("setSecondaryColor")("secondaryColor"))]},{title:"Appearance",fields:[Si("particleSize","Particle size",.02,.3,.005,.16,"setParticleSize"),Si("opacity","Opacity",.1,1,.05,.9,"setOpacity",{random:!1}),Si("faceScale","Face",1.5,4.5,.1,2.8,"setFaceScale"),Si("scale","Scale",.2,3,.05,1,"setScale",{random:!1}),Si("depthSpread","Depth",.2,2,.05,1.1,"setDepthSpread")]},{title:"Motion",fields:[Si("breathingSpeed","Breathing speed",.1,4,.1,1,"setBreathingSpeed"),Si("breathingAmplitude","Breathing",0,.03,.001,.006,"setBreathingAmplitude"),Si("driftSpeed","Drift speed",0,2,.05,.18,"setDriftSpeed"),Si("driftAmplitude","Drift",0,.02,.001,.002,"setDriftAmplitude"),Si("listeningPulse","Listening pulse",0,2,.05,.35,"setListeningPulse"),Si("thinkingSpeed","Thinking speed",.5,6,.1,1.8,"setThinkingSpeed")]},{title:"Ambient",fields:[Si("ambientParticles","Particles",0,200,5,40,"setAmbientParticles"),Si("ambientRadius","Radius",1,10,.5,4.2,"setAmbientRadius")]}],audio:[{title:"Speaking",fields:[Si("mouthAmplitude","Mouth",0,2,.05,.7,"setMouthAmplitude"),Si("speakingReactivity","Reactivity",0,3,.1,1.6,"setSpeakingReactivity")]}]},us={blob:BM,eleven:HM,jarvis:VM,"black-hole":GM,eye:WM,particles:XM},cu=t=>Object.fromEntries(Wl(t).map(e=>[e.key,e.value])),Wl=t=>["avatar","audio"].flatMap(e=>us[t][e].flatMap(i=>i.fields)),qM=t=>{let e=Math.min(1,1.5/Math.max(t.spikes.x,t.spikes.y,t.spikes.z));return{skin:t.skin,colorX:t.colors.x,colorY:t.colors.y,colorZ:t.colors.z,scale:t.scale,opacity:t.opacity,shininess:t.shininess,lightIntensity:t.lightIntensity,wireframe:t.wireframe,resolution:t.resolution,breathing:t.breathing,...In("spikes",t.spikes),...In("amplitude",t.amplitude),...In("time",t.time),...In("rotation",t.rotation),...In("orientation",t.orientation),reactivity:1.45*e,spikeDensity:1.18*e}},In=(t,{x:e,y:i,z:n})=>({[t+"X"]:e,[t+"Y"]:i,[t+"Z"]:n}),YM=({skin:t={},shape:e={},animation:i={}})=>({...t.type&&{skin:t.type},...t.colors&&{colorX:t.colors.x,colorY:t.colors.y,colorZ:t.colors.z},...Vl(t,["opacity","shininess","lightIntensity","wireframe","resolution"]),...t.glassMode!==void 0&&{glass:t.glassMode},...e.scale&&{scale:e.scale},...e.spikes&&In("spikes",e.spikes),...e.amplitude&&In("amplitude",e.amplitude),...i.time&&In("time",i.time),...i.rotation&&In("rotation",i.rotation),...i.breathing!==void 0&&{breathing:i.breathing}}),Vl=(t,e)=>Object.fromEntries(e.filter(i=>t[i]!==void 0).map(i=>[i,t[i]])),ZM=({colorScheme:t,colors:e={},core:i={},disk:n={},effects:s={},animation:r={}})=>({...t&&{colorScheme:t.preset},...e,...i.blackHoleRadius&&{blackHoleRadius:i.blackHoleRadius},...i.eventHorizonRadius&&{eventHorizonRadius:i.eventHorizonRadius},...Vl(i,["glowIntensity","pulseSpeed"]),...n.innerRadius!==void 0&&{diskInnerRadius:n.innerRadius},...n.outerRadius&&{diskOuterRadius:n.outerRadius},...n.flowSpeed!==void 0&&{diskFlowSpeed:n.flowSpeed},...n.noiseScale&&{diskNoiseScale:n.noiseScale},...n.density&&{diskDensity:n.density},...n.tiltAngle&&{diskTilt:Math.round(n.tiltAngle/cs)},...s,...Vl(r,["autoRotate","diskRotationSpeed","starsRotationSpeed"])}),jM=({palettePreset:t,geometry:e={},detail:i={},color:n={},animation:s={},audioEffects:r={},scale:o})=>({...t&&{palettePreset:t},...e,...i,...n,...s,...r.reactivity!==void 0&&{audioReactivity:r.reactivity},...Vl(r,["pupilResponse","shimmerResponse"]),...r.smoothing!==void 0&&{audioSmoothing:r.smoothing},...o&&{scale:o}}),hu=[...Object.entries(Xg).map(([t,e])=>({id:t,name:Dn(t),avatar:"blob",values:qM(e),colors:[e.colors.x,e.colors.y,e.colors.z]})),...ou.map(t=>({id:`kwami-${t.id}`,name:t.name,avatar:"blob",values:YM(t.blob),colors:Object.values(t.blob.skin?.colors??{})})),...Object.entries(Yg).map(([t,[e,i]])=>({id:t,name:Dn(t),avatar:"eleven",values:{palette:Pn[t]?t:"eleven",darker:e,lighter:i},colors:[e,i]})),...Object.entries(qg).map(([t,e])=>({id:`lex-${t}`,name:Dn(t),avatar:"jarvis",values:{...e,alert:"#ff3d6e"},colors:[e.primary,e.secondary,e.accent]})),...Object.entries(Sr).map(([t,e])=>({id:t,name:Dn(t),avatar:"jarvis",values:{palette:t,primary:e.primary,secondary:e.secondary,accent:e.accent,alert:e.alert},colors:[e.primary,e.secondary,e.accent]})),...au.map(t=>({id:t.id,name:t.name,avatar:"black-hole",values:ZM(t.blackHole),colors:Object.values(t.blackHole.colors??{}).slice(0,3)})),...lu.map(t=>({id:t.id,name:t.name,avatar:"eye",values:jM(t.eyeIris),colors:[t.eyeIris.color?.base,t.eyeIris.color?.secondary,t.eyeIris.color?.accent].filter(Boolean)}))],Je=(t,e,i)=>{t=(t%360+360)%360,e=Math.min(100,e)/100,i=Math.min(100,i)/100;let n=o=>(o+t/30)%12,s=e*Math.min(i,1-i),r=o=>Math.round(255*(i-s*Math.max(-1,Math.min(n(o)-3,9-n(o),1)))).toString(16).padStart(2,"0");return`#${r(0)}${r(8)}${r(4)}`},Se=(t,e)=>t+Math.random()*e,uu={complementary:()=>{let t=Se(0,360),e=Se(60,30),i=Se(45,20);return[Je(t,e,i),Je(t+180,e,i),Je(t+180,e*.7,i+15)]},analogous:()=>{let t=Se(0,360),e=Se(55,35),i=Se(45,20);return[Je(t,e,i),Je(t+30,e,i+5),Je(t-30,e,i-5)]},triadic:()=>{let t=Se(0,360),e=Se(60,30),i=Se(50,15);return[Je(t,e,i),Je(t+120,e,i),Je(t+240,e,i)]},split:()=>{let t=Se(0,360),e=Se(60,30),i=Se(50,15);return[Je(t,e,i),Je(t+150,e,i),Je(t+210,e,i)]},mono:()=>{let t=Se(0,360),e=Se(50,40);return[Je(t,e,Se(30,15)),Je(t,e*.8,Se(50,10)),Je(t,e*.6,Se(70,10))]},warm:()=>{let t=Se(0,60),e=Se(65,30),i=Se(50,15);return[Je(t,e,i),Je(t+Se(20,20),e,i+5),Je(t+Se(-10,10),e*.9,i-5)]},cool:()=>{let t=Se(180,80),e=Se(55,35),i=Se(45,20);return[Je(t,e,i),Je(t+Se(25,20),e,i+5),Je(t+Se(-20,15),e*.85,i-5)]},pastel:()=>{let t=Se(0,360),e=t+Se(60,60),i=e+Se(60,60);return[Je(t,Se(40,20),Se(80,10)),Je(e,Se(35,25),Se(78,12)),Je(i,Se(38,22),Se(82,8))]},vibrant:()=>{let t=Se(0,360),e=t+Se(90,60),i=e+Se(90,60);return[Je(t,Se(85,15),Se(50,10)),Je(e,Se(80,20),Se(52,10)),Je(i,Se(82,18),Se(48,12))]},sunset:()=>[Je(Se(15,20),Se(80,20),Se(55,15)),Je(Se(330,30),Se(70,25),Se(60,15)),Je(Se(270,40),Se(50,30),Se(45,20))],ocean:()=>[Je(Se(200,20),Se(70,25),Se(45,15)),Je(Se(175,25),Se(60,30),Se(50,15)),Je(Se(210,30),Se(55,35),Se(55,20))],forest:()=>[Je(Se(90,40),Se(40,35),Se(35,20)),Je(Se(30,20),Se(35,30),Se(30,20)),Je(Se(70,50),Se(45,30),Se(45,20))]};function Zg(t){return t.kind==="range"?Math.round((t.min+Math.random()*(t.max-t.min))/t.step)*t.step:t.kind==="toggle"?Math.random()<.5:t.kind==="choice"?t.options[Math.floor(Math.random()*t.options.length)][0]:t.kind==="color"?Je(Se(0,360),Se(50,45),Se(40,35)):t.value}var Ro={fov:40,distance:14},KM={fov:100,distance:6},$M=.9,Kg=8,JM=15,QM=3e3,$g=performance.now(),Jg=[],Qg=window.requestAnimationFrame.bind(window);window.requestAnimationFrame=t=>performance.now()-$g<QM?Qg(t):(Jg.push(t),0);rt.setLevel("warn");var e0=document.getElementById("kwami"),en=new ru(e0,{renderer:"blob-xyz",scene:{enableControls:!1,enableShadows:!1,fov:Ro.fov,cameraPosition:{x:0,y:0,z:Ro.distance},background:{type:"transparent"}},jarvis:{backdrop:!1}}),Mi="blob",$t=cu(Mi),ds="idle",ql=0,Is=0,fu=en.getAudio();fu.getAudioContext()?.close().catch(()=>{});var du=256,t0=t=>{let e=t.length;if(Is<=.004)return t.fill(0);let i=performance.now();for(let n=0;n<e;n++){let s=n/e,r=Math.exp(-((s-.12)**2)/.035)+.35*Math.exp(-((s-.42)**2)/.06),o=.82+.18*Math.sin(i*.011+n*.37);t[n]=Math.min(255,Math.round(255*Is*r*o))}return t},e1=new Uint8Array(du),t1={frequencyBinCount:du,fftSize:du*2,getByteFrequencyData:t0};fu.getAnalyser=()=>t1;fu.getFrequencyData=()=>t0(e1);function i0(){Is+=(ql-Is)*(ql>Is?.5:.12),Is<.002&&(Is=0);let t=en.getBlob();t&&ds==="thinking"&&!t.isThinking&&t.startThinking(),requestAnimationFrame(i0)}requestAnimationFrame(i0);var n0=()=>us[Mi].get(en);function s0(){let t=innerWidth,e=innerHeight;if(t<=0||e<=0)return;en.getScene().resize(t,e);let i=en.getBlob();if(i&&Mi==="blob"){let s=Ro.fov/2*(Math.PI/180),r=Math.atan($M*Math.tan(s)*Math.min(1,t/e)),o=Math.max(1.2,1+.14*Math.max($t.amplitudeX,$t.amplitudeY,$t.amplitudeZ));i.setScale(Math.min($t.scale,Ro.distance*Math.sin(r)/o))}let n=en.getJarvis();if(n&&Mi==="jarvis"){let s=Math.min(t,e),r=s>=320;n.setQuality($t.quality!=="auto"?$t.quality:s<300?"low":"medium"),n.setPanels($t.panels&&r),n.setLabels($t.labels&&r),n.setGrid($t.grid&&r)}}addEventListener("resize",s0);function Xl(t){let e=n0();if(!e)return;let i=new Set(Wl(Mi).filter(n=>t.includes(n.key)&&n.set).map(n=>n.set));for(let n of i)try{n(e,$t)}catch(s){console.warn("kwami: a setting failed",s)}s0()}var i1=t=>Wl(Mi).find(e=>e.key===t),n1=(t,e)=>t.kind==="range"?Math.min(t.max,Math.max(t.min,Number(e))):e,jg=t=>t.map(({title:e,palettes:i,fields:n})=>({title:e,palettes:!!i,fields:n.map(({set:s,derive:r,...o})=>o)}));window.kwami={schema:()=>({avatars:Object.entries(us).map(([t,e])=>({id:t,name:e.name,avatar:jg(e.avatar),audio:jg(e.audio)})),templates:hu.map(({id:t,name:e,avatar:i,colors:n})=>({id:t,name:e,avatar:i,colors:n})),palettes:Object.keys(uu)}),look({avatar:t="blob",template:e,edits:i={}}={}){if(!us[t])return null;if(t!==Mi){let{fov:s,distance:r}=t==="blob"?Ro:KM,o=en.getScene().camera;Object.assign(o,{fov:s,zoom:1}),o.position.set(0,0,r),o.updateProjectionMatrix(),en.switchRenderer(us[t].renderer),Mi=t,Mi!=="blob"&&en.setState(ds),e0.style.maskImage=Mi==="black-hole"?"radial-gradient(closest-side, #000 70%, transparent)":""}let n=hu.find(s=>s.id===e&&s.avatar===Mi)?.values??{};return $t={...cu(Mi),...n,...i},Xl(Object.keys($t)),$t},change(t,e){let i=i1(t);if(!i)return{};let n={[t]:n1(i,e)};return Object.assign($t,n),i.derive&&Object.assign(n,i.derive($t,n0())),Object.assign($t,n),Xl(Object.keys(n)),n},random(t){let e=[...us[Mi].avatar,...us[Mi].audio].filter(n=>!t||n.title===t),i={};for(let n of e)for(let s of n.fields)s.random!==!1&&s.kind!=="text"&&(i[s.key]=Zg(s));return Object.assign($t,i),Xl(Object.keys(i)),i},palette(t){let e=uu[t];if(!e)return{};let[i,n,s]=e(),r={blob:["colorX","colorY","colorZ"],eleven:["darker","lighter"],jarvis:["primary","secondary","accent"]}[Mi]??[],o=Object.fromEntries(r.map((a,l)=>[a,[i,n,s][l]]));return Object.assign($t,o),Xl(Object.keys(o)),o},set(t,e){if(ql=Math.min(1,Math.max(0,Number(e)||0)),t!==ds){ds=t;let i=en.getBlob();i?ds==="thinking"&&!i.isThinking?i.startThinking():ds!=="thinking"&&i.isThinking&&i.stopThinking():en.setState(ds)}Pl(ds==="idle"&&ql===0?Kg:JM)},seen(){$g=performance.now(),Jg.splice(0).forEach(Qg)},gpu(){let t=document.createElement("canvas").getContext("webgl2"),e=t?.getExtension("WEBGL_debug_renderer_info");return t?String(t.getParameter(e?e.UNMASKED_RENDERER_WEBGL:t.RENDERER)):""}};Pl(Kg);window.kwami.look({avatar:"blob",template:"kwami"});})();
/*! Bundled license information:

three/build/three.core.js:
three/build/three.module.js:
  (**
   * @license
   * Copyright 2010-2026 Three.js Authors
   * SPDX-License-Identifier: MIT
   *)
*/
